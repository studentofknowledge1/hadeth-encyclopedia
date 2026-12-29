//! The app on Android. The data's archive is fetched by the system's own download service, or copied from a file the person
//! has; what neither Tauri nor its own plugins do is in one class in Kotlin (gen/android, Phone.kt).

use std::fs;
use std::io::{Read as _, Write as _};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use axum::extract::Query;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use talib_api::{ApiError, Config, ContentSource};
use talib_core::data::{self, ARCHIVE};
use tauri::plugin::{Builder, PluginHandle};
use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_dialog::{DialogExt, FilePath, MessageDialogButtons};
use tauri_plugin_fs::{FsExt, OpenOptions};
use tauri_plugin_opener::OpenerExt;

/// The package of Phone.kt: the app's identifier (tauri.android.conf.json).
const PACKAGE: &str = "io.github.studentofknowledge1.talib";

/// The first Chromium that has all the page asks for (`popover`; app/ui). An older web view leaves the page blank, or
/// without its menus.
const OLDEST_WEB_VIEW: u32 = 114;

/// The Kotlin class.
pub struct Phone<R: Runtime> {
    class: PluginHandle<R>,
    app: AppHandle<R>,
    copying: Arc<Mutex<Copying>>,
}

impl<R: Runtime> Clone for Phone<R> {
    fn clone(&self) -> Self {
        Self {
            class: self.class.clone(),
            app: self.app.clone(),
            copying: Arc::clone(&self.copying),
        }
    }
}

/// The archive copied from a file the person has.
enum Copying {
    No,
    /// until this says that it is stopped
    Going(Arc<AtomicBool>),
    Failed(String),
}

/// Where the archive is: nowhere yet, being fetched (or copied from a file the person has), or here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum FetchState {
    None,
    Running,
    /// it goes on by itself when there is a network of the kind allowed
    Waiting,
    Failed,
    Here,
}

/// How the archive's fetching stands.
#[derive(Debug, Serialize, Deserialize)]
struct Fetch {
    state: FetchState,
    done: u64,
    /// why it waits or failed, as Phone.kt names it; `copy` when it is copied from a file
    why: Option<String>,
    /// the archive's size
    #[serde(default)]
    total: u64,
    /// the free bytes that the archive and what is made of it need, less what is there already
    #[serde(default)]
    needed: u64,
    #[serde(default)]
    free: u64,
}

impl Fetch {
    fn at(state: FetchState, done: u64, why: Option<&str>) -> Self {
        Self {
            state,
            done,
            why: why.map(str::to_owned),
            total: 0,
            needed: 0,
            free: 0,
        }
    }
}

/// Which network the archive may be fetched on.
#[derive(Deserialize)]
struct Network {
    /// a network that is paid by the amount too (the phone's own)
    metered: bool,
}

/// Registers the class, and keeps it for the app.
pub fn init<R: Runtime>(app: &AppHandle<R>) -> Result<(), Box<dyn std::error::Error>> {
    app.plugin(tauri_plugin_dialog::init())?;
    app.plugin(tauri_plugin_fs::init())?;
    app.plugin(tauri_plugin_opener::init())?;
    app.plugin(
        Builder::<R>::new("phone")
            .setup(|app, api| {
                app.manage(Phone {
                    class: api.register_android_plugin(PACKAGE, "Phone")?,
                    app: app.clone(),
                    copying: Arc::new(Mutex::new(Copying::No)),
                });
                Ok(())
            })
            .build(),
    )?;
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || refuse_old_web_view(&app));
    Ok(())
}

/// Says that the phone's web view is too old for the page, and ends.
fn refuse_old_web_view<R: Runtime>(app: &AppHandle<R>) {
    let Some(version) = tauri::webview_version()
        .ok()
        .and_then(|v| v.split('.').next()?.parse::<u32>().ok())
        .filter(|v| *v < OLDEST_WEB_VIEW)
    else {
        return;
    };
    app.dialog()
        .message(format!(
            "يحتاج البرنامج إلى تحديث «Android System WebView»، وهو من أجزاء النظام: عندك الإصدار {}، والمطلوب {} \
             فما بعده. حدّثه من متجر التطبيقات أو من تحديثات النظام، ثم افتح البرنامج.",
            arabic(version),
            arabic(OLDEST_WEB_VIEW)
        ))
        .buttons(MessageDialogButtons::OkCustom("إغلاق".to_owned()))
        .blocking_show();
    app.exit(0);
}

/// A number in the Arabic digits, as the page writes its own.
fn arabic(n: u32) -> String {
    n.to_string()
        .chars()
        .filter_map(|c| c.to_digit(10).and_then(|d| char::from_u32('٠' as u32 + d)))
        .collect()
}

fn internal(e: impl std::fmt::Display) -> ApiError {
    ApiError::Internal(e.to_string())
}

impl<R: Runtime> Phone<R> {
    pub fn of(app: &AppHandle<R>) -> Self {
        app.state::<Self>().inner().clone()
    }

    fn call<T: DeserializeOwned>(
        &self,
        command: &str,
        args: impl Serialize,
    ) -> Result<T, ApiError> {
        self.class
            .run_mobile_plugin(command, args)
            .map_err(|e| ApiError::Internal(format!("{command}: {e}")))
    }

    /// Where the download service writes for the app: a folder of its own in the phone's shared storage.
    fn folder(&self) -> Result<PathBuf, ApiError> {
        self.app.path().download_dir().map_err(internal)
    }

    /// The archive, there when it is whole; until then it has the other name.
    fn archive(&self) -> Result<(PathBuf, PathBuf), ApiError> {
        let folder = self.folder()?;
        Ok((folder.join(ARCHIVE.name), folder.join(part())))
    }

    /// The app's files are not on a disk as a program's are on a computer: the data is made of the archive the phone
    /// fetches.
    pub fn config(&self, config: Config) -> Result<Config, ApiError> {
        let ContentSource::Built { dir, free, .. } = config.content else {
            return Ok(config);
        };
        Ok(Config {
            content: ContentSource::Built {
                packed: self.archive()?.0,
                dir,
                free,
            },
            ..config
        })
    }

    pub fn open(&self, url: &str) -> Result<(), ApiError> {
        self.app
            .opener()
            .open_url(url, None::<&str>)
            .map_err(internal)
    }

    /// Writes a file of the window's to where the person said.
    pub fn write(&self, to: FilePath, bytes: &[u8]) -> std::io::Result<()> {
        let mut how = OpenOptions::new();
        how.write(true).truncate(true);
        self.app.fs().open(to, how)?.write_all(bytes)
    }

    fn copying(&self) -> std::sync::MutexGuard<'_, Copying> {
        self.copying.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Fetches the archive, from its start.
    fn start(&self, metered: bool) -> Result<(), ApiError> {
        self.stop()?;
        self.call::<Value>(
            "start",
            json!({ "url": ARCHIVE.url, "file": part(), "metered": metered }),
        )
        .map(drop)
    }

    /// What was fetched or copied so far goes, and the download with it.
    fn stop(&self) -> Result<(), ApiError> {
        if let Copying::Going(stopped) = std::mem::replace(&mut *self.copying(), Copying::No) {
            stopped.store(true, Ordering::Relaxed);
        }
        self.call::<Value>("stop", ())?;
        let _ = fs::remove_file(self.archive()?.1);
        Ok(())
    }

    /// Takes the archive from a file the person chooses, in the system's own dialog.
    fn choose(&self) -> Result<(), ApiError> {
        let Some(file) = self.app.dialog().file().blocking_pick_file() else {
            return Ok(());
        };
        self.stop()?;
        let mut how = OpenOptions::new();
        how.read(true);
        let from = self.app.fs().open(file, how).map_err(internal)?;
        let (whole, part) = self.archive()?;
        let to = fs::File::create(&part).map_err(internal)?;
        let stopped = Arc::new(AtomicBool::new(false));
        *self.copying() = Copying::Going(Arc::clone(&stopped));
        let phone = self.clone();
        std::thread::spawn(move || {
            let copied = copy(from, to, &stopped).and_then(|()| fs::rename(&part, &whole));
            let mut copying = phone.copying();
            if stopped.load(Ordering::Relaxed) {
                return;
            }
            *copying = match copied {
                Ok(()) => Copying::No,
                Err(e) => {
                    let _ = fs::remove_file(&part);
                    Copying::Failed(e.to_string())
                }
            };
        });
        Ok(())
    }

    fn standing(&self) -> Result<Fetch, ApiError> {
        let (whole, part) = self.archive()?;
        if whole.exists() {
            return Ok(Fetch::at(FetchState::Here, ARCHIVE.bytes, None));
        }
        match &*self.copying() {
            Copying::Going(_) => {
                let done = part.metadata().map_or(0, |m| m.len());
                return Ok(Fetch::at(FetchState::Running, done, Some("copy")));
            }
            Copying::Failed(why) => return Ok(Fetch::at(FetchState::Failed, 0, Some(why))),
            Copying::No => {}
        }
        let fetch: Fetch = self.call("standing", ())?;
        if fetch.state != FetchState::Here {
            return Ok(fetch);
        }
        if fs::rename(&part, &whole).is_err() {
            return Ok(Fetch::at(FetchState::Failed, 0, Some("gone")));
        }
        // later: the service takes its notification away by itself first, and one of a download already gone would stay
        let phone = self.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(5));
            phone.call::<Value>("stop", ())
        });
        Ok(fetch)
    }

    fn fetch(&self) -> Result<Fetch, ApiError> {
        let fetch = self.standing()?;
        let built = data::read_manifest(ARCHIVE.name.as_ref())
            .ok()
            .and_then(|m| data::room(&m))
            .unwrap_or(0);
        Ok(Fetch {
            total: ARCHIVE.bytes,
            needed: built + ARCHIVE.bytes.saturating_sub(fetch.done),
            free: data::free_space(&self.folder()?).unwrap_or(0),
            ..fetch
        })
    }
}

/// The archive's name until it is whole.
fn part() -> String {
    format!("{}.part", ARCHIVE.name)
}

/// All of `from` into `to`, a mebibyte at a time, or what there is of it when it is stopped.
fn copy(mut from: fs::File, mut to: fs::File, stopped: &AtomicBool) -> std::io::Result<()> {
    let mut some = vec![0; 1 << 20];
    while !stopped.load(Ordering::Relaxed) {
        let n = from.read(&mut some)?;
        if n == 0 {
            break;
        }
        to.write_all(&some[..n])?;
    }
    to.sync_all()
}

/// The answer of what is asked of the phone, off the threads that serve the window.
async fn answer<T: Serialize + Send + 'static>(
    work: impl FnOnce() -> Result<T, ApiError> + Send + 'static,
) -> Result<Json<T>, ApiError> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(internal)?
        .map(Json)
}

/// The window's routes of the phone: `GET /window/fetch`, how the archive's fetching stands;
/// `POST /window/fetch/start?metered=`, `/window/fetch/stop`, and `/window/fetch/choose`, which takes it from a file the person
/// has; `POST /window/print`, the page printed; `POST /window/leave`, the app behind the others.
pub fn routes<R: Runtime>(phone: Phone<R>) -> Router {
    /// A `POST` that asks one thing of the phone.
    fn ask<R: Runtime, T: Serialize + Send + 'static>(
        phone: &Phone<R>,
        what: fn(&Phone<R>) -> Result<T, ApiError>,
    ) -> axum::routing::MethodRouter {
        let phone = phone.clone();
        post(move || answer(move || what(&phone)))
    }
    let (told, begin) = (phone.clone(), phone.clone());
    let told = move || answer(move || told.fetch());
    let begin =
        move |Query(Network { metered }): Query<Network>| answer(move || begin.start(metered));
    Router::new()
        .route("/window/fetch", get(told))
        .route("/window/fetch/start", post(begin))
        .route("/window/fetch/stop", ask(&phone, Phone::stop))
        .route("/window/fetch/choose", ask(&phone, Phone::choose))
        .route(
            "/window/print",
            ask(&phone, |p| p.call::<Value>("print", ())),
        )
        .route(
            "/window/leave",
            ask(&phone, |p| p.call::<Value>("leave", ())),
        )
}
