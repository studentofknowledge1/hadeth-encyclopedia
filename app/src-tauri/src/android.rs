//! What the app asks of Android, through its one class in Kotlin (gen/android, Phone.kt): the data's archive fetched by the
//! system's own download service, a link opened outside, a file saved where the person says.

use std::path::PathBuf;

use axum::extract::Query;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use talib_api::{ApiError, Config, ContentSource};
use talib_core::data::{self, ARCHIVE};
use tauri::plugin::{Builder, PluginHandle};
use tauri::{AppHandle, Manager, Runtime};

/// The package of Phone.kt: the app's identifier (tauri.android.conf.json).
const PACKAGE: &str = "io.github.studentofknowledge1.talib";

/// The Kotlin class.
pub struct Phone<R: Runtime>(PluginHandle<R>);

impl<R: Runtime> Clone for Phone<R> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

#[derive(Deserialize)]
struct Place {
    path: PathBuf,
}

#[derive(Deserialize)]
struct SavedAs {
    name: Option<String>,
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
    /// why it waits or failed, as Phone.kt names it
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

/// Which network the archive may be fetched on.
#[derive(Deserialize)]
struct Network {
    /// a network that is paid by the amount too (the phone's own)
    metered: bool,
}

/// Whether the screen stays on.
#[derive(Deserialize)]
struct Awake {
    on: bool,
}

/// Registers the class, and keeps it for the app.
pub fn init<R: Runtime>(app: &AppHandle<R>) -> Result<(), Box<dyn std::error::Error>> {
    app.plugin(
        Builder::<R>::new("phone")
            .setup(|app, api| {
                app.manage(Phone(api.register_android_plugin(PACKAGE, "Phone")?));
                Ok(())
            })
            .build(),
    )?;
    Ok(())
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
        self.0
            .run_mobile_plugin(command, args)
            .map_err(|e| ApiError::Internal(format!("{command}: {e}")))
    }

    /// The app's files are not on a disk as a program's are on a computer: the data is made of the archive the phone
    /// fetches.
    pub fn config(&self, config: Config) -> Result<Config, ApiError> {
        let ContentSource::Built { dir, free, .. } = config.content else {
            return Ok(config);
        };
        let Place { path } = self.call("place", serde_json::json!({ "name": ARCHIVE.name }))?;
        Ok(Config {
            content: ContentSource::Built {
                packed: path,
                dir,
                free,
            },
            ..config
        })
    }

    pub fn open(&self, url: &str) -> Result<(), ApiError> {
        self.call::<serde_json::Value>("open", serde_json::json!({ "url": url }))
            .map(drop)
    }

    /// Asks where, and writes the text there; its name, or none when the person closed the dialog.
    pub fn save(&self, name: &str, text: &str) -> Result<Option<String>, ApiError> {
        self.call::<SavedAs>("save", serde_json::json!({ "name": name, "text": text }))
            .map(|s| s.name)
    }

    fn fetch(&self) -> Result<Fetch, ApiError> {
        let fetch: Fetch = self.call("fetch", serde_json::json!({ "name": ARCHIVE.name }))?;
        let built = data::read_manifest(ARCHIVE.name.as_ref())
            .ok()
            .and_then(|m| data::room(&m))
            .unwrap_or(0);
        Ok(Fetch {
            total: ARCHIVE.bytes,
            needed: built + ARCHIVE.bytes.saturating_sub(fetch.done),
            ..fetch
        })
    }
}

async fn on_its_thread<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, ApiError> + Send + 'static,
) -> Result<T, ApiError> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?
}

/// The window's routes of the archive: `GET /window/fetch`, how it stands; `POST /window/fetch/start?metered=`,
/// `/window/fetch/stop`, and `/window/fetch/choose`, which takes it from a file the person has. And
/// `POST /window/awake?on=`: the screen stays on while the content is made of it; `POST /window/print`: the page printed.
pub fn routes<R: Runtime>(phone: Phone<R>) -> Router {
    let (start, stop, choose) = (phone.clone(), phone.clone(), phone.clone());
    let (light, paper) = (phone.clone(), phone.clone());
    let told = move || async move { on_its_thread(move || phone.fetch()).await.map(Json) };
    let begin = move |Query(Network { metered }): Query<Network>| async move {
        on_its_thread(move || {
            start.call::<serde_json::Value>(
                "start",
                serde_json::json!({ "url": ARCHIVE.url, "name": ARCHIVE.name, "metered": metered }),
            )
        })
        .await
        .map(Json)
    };
    let end = move || async move {
        on_its_thread(move || {
            stop.call::<serde_json::Value>("stop", serde_json::json!({ "name": ARCHIVE.name }))
        })
        .await
        .map(Json)
    };
    let from_file = move || async move {
        on_its_thread(move || {
            choose.call::<serde_json::Value>("choose", serde_json::json!({ "name": ARCHIVE.name }))
        })
        .await
        .map(Json)
    };
    let awake = move |Query(Awake { on }): Query<Awake>| async move {
        on_its_thread(move || {
            light.call::<serde_json::Value>("awake", serde_json::json!({ "on": on }))
        })
        .await
        .map(Json)
    };
    let print = move || async move {
        on_its_thread(move || paper.call::<serde_json::Value>("print", ()))
            .await
            .map(Json)
    };
    Router::new()
        .route("/window/print", post(print))
        .route("/window/awake", post(awake))
        .route("/window/fetch", get(told))
        .route("/window/fetch/start", post(begin))
        .route("/window/fetch/stop", post(end))
        .route("/window/fetch/choose", post(from_file))
}
