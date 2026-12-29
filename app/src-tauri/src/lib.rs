//! The Tauri shell: the `/v1` API (crates/talib-api) mounted in memory behind the `talib://` URI scheme, the loopback
//! server started when the user's setting turns it on, the window, and the system's dialog that asks where a file of
//! the window's is saved (`/window/save`). Nothing here reads the data or the
//! environment: talib-api's [`Config::resolve`] names the files, and its state opens them.

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used, clippy::panic))]

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::{Arc, OnceLock};

use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Query};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use talib_api::{ApiError, AppState, Config, dispatch, router};
#[cfg(desktop)]
use tauri::webview::NewWindowResponse;
use tauri::{App, AppHandle, Manager, Runtime, Url, WebviewWindowBuilder};
#[cfg(desktop)]
use tauri_plugin_dialog::DialogExt;

#[cfg(target_os = "android")]
mod android;

/// The URI scheme the window's `fetch` reaches the API through: `talib://localhost/v1/…` on Linux and macOS,
/// `http://talib.localhost/v1/…` on Windows and Android (Tauri's custom protocols); the API reads only the path.
const SCHEME: &str = "talib";

/// The origins of the app's own window: `tauri://localhost` (Linux, macOS), `http://tauri.localhost` and
/// `https://tauri.localhost` (Windows and Android, per `useHttpsScheme`). Tauri's own protocols name the same (`window_origin`).
const WINDOW_ORIGINS: [&str; 3] = [
    "tauri://localhost",
    "http://tauri.localhost",
    "https://tauri.localhost",
];

/// The dev server's origin (`devUrl` in tauri.conf.json), the window's in a debug build only.
const DEV_ORIGIN: &str = "http://localhost:1420";

/// Whether `origin` is the app's own window; the dev server's only when `dev` (a debug build).
fn is_window(origin: &[u8], dev: bool) -> bool {
    WINDOW_ORIGINS.iter().any(|o| o.as_bytes() == origin)
        || (dev && origin == DEV_ORIGIN.as_bytes())
}

/// The addresses outside the program that its window names (app/ui/src/outside.ts), opened in the system's browser or mail
/// program: where a problem is reported, the latest version to download, the data (on Android), and the developer's mail.
const OUTSIDE: [&str; 4] = [
    "https://github.com/studentofknowledge1/hadeth-encyclopedia/issues",
    "https://github.com/studentofknowledge1/hadeth-encyclopedia/releases/latest",
    "https://github.com/studentofknowledge1/hadeth-encyclopedia/releases/tag/data-1",
    "mailto:iresearch@tutanota.com",
];

/// The API, once the app has set it up (building the router costs about 5 ms); until then the scheme answers 503
/// `starting`.
type Api = Arc<OnceLock<Router>>;

/// Where the system keeps the app's files.
#[derive(Clone)]
struct Dirs {
    /// the app's data folder: user.db
    data: PathBuf,
    /// the app's local data folder: the built content in `content/`; the same folder but on Windows
    local: PathBuf,
    /// the bundled resources: the packed data in `data/`
    resources: PathBuf,
}

/// The app's folders, as the system gives them.
fn dirs<R: Runtime>(app: &App<R>) -> tauri::Result<Dirs> {
    Ok(Dirs {
        data: app.path().app_data_dir()?,
        local: app.path().app_local_data_dir()?,
        resources: app.path().resource_dir()?,
    })
}

/// The files the API serves from: talib-api reads its `TALIB_*` variables, and the system's folders fill the rest.
fn config(dirs: &Dirs) -> Config {
    resolve(|k| std::env::var_os(k), dirs)
}

fn resolve(env: impl Fn(&str) -> Option<OsString>, dirs: &Dirs) -> Config {
    Config::resolve(env, &dirs.data, &dirs.local, &dirs.resources)
}

/// Whether the app keeps one window over its own user.db: not when the config names another (the E2E suites start
/// and stop the app back to back, each on a user.db of its own).
#[cfg(desktop)]
fn single_instance(config: &Config, dirs: &Dirs) -> bool {
    config.user_db == resolve(|_| None, dirs).user_db
}

/// The launch: user.db and the content opened (when built or given), the API handed to the scheme, and the loopback
/// server started if the setting says so.
fn setup(
    config: Config,
    api: &OnceLock<Router>,
    window: Router,
) -> Result<AppState, Box<dyn std::error::Error>> {
    if let Some(dir) = config.user_db.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let state = AppState::open(config);
    api.set(router(state.clone()).merge(window))
        .map_err(|_| "the API was set up twice")?;
    let loopback = state.clone();
    tauri::async_runtime::spawn(async move {
        if let Err(e) = loopback.start_loopback().await {
            eprintln!("talib: the loopback server: {e}");
        }
    });
    Ok(state)
}

/// The name a file of the window's is offered under.
#[derive(Deserialize)]
struct FileName {
    name: String,
}

/// Where it was saved; null when the person closed the dialog.
#[derive(Serialize)]
struct Saved {
    path: Option<String>,
}

/// What the window alone may ask, not the API's other callers (the loopback server has none of it):
/// `POST /window/save?name=<name>`, the body saved as a file where the person says.
fn window_routes<R: Runtime>(app: &AppHandle<R>) -> Router {
    let app = app.clone();
    #[cfg(target_os = "android")]
    let phone = app.clone();
    let save = move |Query(FileName { name }): Query<FileName>, body: Bytes| async move {
        tauri::async_runtime::spawn_blocking(move || save(&app, &name, &body))
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?
            .map(|path| {
                Json(Saved {
                    path: path.map(|p| p.display().to_string()),
                })
            })
    };
    let routes = Router::new()
        .route("/window/save", axum::routing::post(save))
        .layer(DefaultBodyLimit::max(talib_api::RESTORE_LIMIT));
    #[cfg(target_os = "android")]
    let routes = routes.merge(android::routes(android::Phone::of(&phone)));
    routes
}

/// Android's own dialog names a document of some other program's, not a path: the class in Kotlin writes it.
#[cfg(target_os = "android")]
fn save<R: Runtime>(
    app: &AppHandle<R>,
    name: &str,
    bytes: &[u8],
) -> Result<Option<PathBuf>, ApiError> {
    let text = std::str::from_utf8(bytes).map_err(|e| ApiError::BadRequest(e.to_string()))?;
    android::Phone::of(app)
        .save(name, text)
        .map(|saved| saved.map(PathBuf::from))
}

/// Asks where, in the system's own dialog, and writes the file there. `TALIB_SAVE_DIR`, for the tests, which cannot
/// drive that dialog, is the folder it is written in without asking.
#[cfg(desktop)]
fn save<R: Runtime>(
    app: &AppHandle<R>,
    name: &str,
    bytes: &[u8],
) -> Result<Option<PathBuf>, ApiError> {
    let path = match std::env::var_os("TALIB_SAVE_DIR") {
        Some(dir) => Some(PathBuf::from(dir).join(name)),
        None => {
            let mut ask = app
                .dialog()
                .file()
                .set_title("حفظ نسخة احتياطية")
                .set_file_name(name)
                .add_filter("JSON", &["json"]);
            if let Some(w) = app.get_webview_window("main") {
                ask = ask.set_parent(&w);
            }
            ask.blocking_save_file().and_then(|p| p.into_path().ok())
        }
    };
    if let Some(path) = &path {
        talib_api::write_whole(path, bytes)
            .map_err(|e| ApiError::Internal(format!("{}: {e}", path.display())))?;
    }
    Ok(path)
}

/// One request of the scheme. The window's page is another origin than the scheme, so its `fetch` needs the answer
/// to name the page's origin, and a JSON POST's preflight answered, as Tauri's own protocols do. Only the window's
/// origins are named ([`is_window`]); a request from any other page (a frame, a page navigated to, `null`) is
/// refused, 403 `forbidden_origin` with no CORS header. A request with no Origin (not from a page's cross-origin
/// fetch) gets no CORS header. The loopback server sends none; this is not it.
async fn answer(
    api: &OnceLock<Router>,
    request: http::Request<Vec<u8>>,
    dev: bool,
) -> http::Response<Vec<u8>> {
    use http::header::{
        ACCESS_CONTROL_ALLOW_HEADERS, ACCESS_CONTROL_ALLOW_METHODS, ACCESS_CONTROL_ALLOW_ORIGIN,
        ACCESS_CONTROL_REQUEST_METHOD, ORIGIN,
    };
    let Some(origin) = request.headers().get(ORIGIN).cloned() else {
        return dispatch(api.get().cloned(), request).await;
    };
    if !is_window(origin.as_bytes(), dev) {
        let named = String::from_utf8_lossy(origin.as_bytes()).into_owned();
        return talib_api::ApiError::ForbiddenOrigin(named).into_http();
    }
    let preflight = request.method() == http::Method::OPTIONS
        && request
            .headers()
            .contains_key(ACCESS_CONTROL_REQUEST_METHOD);
    let mut res = if preflight {
        let mut res = http::Response::new(Vec::new());
        *res.status_mut() = http::StatusCode::NO_CONTENT;
        let h = res.headers_mut();
        h.insert(
            ACCESS_CONTROL_ALLOW_METHODS,
            http::HeaderValue::from_static("GET, POST"),
        );
        h.insert(
            ACCESS_CONTROL_ALLOW_HEADERS,
            http::HeaderValue::from_static("content-type"),
        );
        res
    } else {
        dispatch(api.get().cloned(), request).await
    };
    res.headers_mut()
        .insert(ACCESS_CONTROL_ALLOW_ORIGIN, origin);
    res
}

/// A JSON POST of the window's on Android, whose web view hands the scheme a request without its body: the status and the
/// text of the answer, from the same routes.
#[cfg(any(target_os = "android", test))]
async fn posted(api: &OnceLock<Router>, path: &str, body: String) -> (u16, String) {
    let request = http::Request::post(path)
        .header(http::header::CONTENT_TYPE, "application/json")
        .body(body.into_bytes());
    let res = match request {
        Ok(request) => dispatch(api.get().cloned(), request).await,
        Err(e) => ApiError::BadRequest(e.to_string()).into_http(),
    };
    let status = res.status().as_u16();
    (
        status,
        String::from_utf8_lossy(&res.into_body()).into_owned(),
    )
}

/// The page's way to [`posted`] (app/ui/src/api.ts); for the app's own page alone, as the scheme is.
#[cfg(target_os = "android")]
#[tauri::command]
async fn post<R: Runtime>(
    webview: tauri::Webview<R>,
    api: tauri::State<'_, Api>,
    path: String,
    body: String,
) -> Result<(u16, String), String> {
    let url = webview.url().map_err(|e| e.to_string())?;
    if !stays(&url, cfg!(debug_assertions)) {
        return Err(format!("{url} is not the app's page"));
    }
    Ok(posted(&api, &path, body).await)
}

/// The app on `builder` (the real runtime, or the tests' mock one): the scheme, and the setup with `dirs` and
/// `config` (the files).
fn app<R: Runtime>(
    builder: tauri::Builder<R>,
    api: Api,
    dirs: impl Fn(&App<R>) -> tauri::Result<Dirs> + Send + 'static,
    config: impl Fn(&Dirs) -> Config + Send + 'static,
) -> tauri::Builder<R> {
    let for_scheme = Arc::clone(&api);
    #[cfg(target_os = "android")]
    let builder = builder
        .manage(Arc::clone(&api))
        .invoke_handler(tauri::generate_handler![post]);
    builder
        .register_asynchronous_uri_scheme_protocol(SCHEME, move |_ctx, request, responder| {
            let api = Arc::clone(&for_scheme);
            // on the async runtime: talib-api runs SQLite and the search on its blocking threads
            tauri::async_runtime::spawn(async move {
                responder.respond(answer(&api, request, cfg!(debug_assertions)).await);
            });
        })
        .setup(move |app| {
            let dirs = dirs(app)?;
            std::fs::create_dir_all(&dirs.data)?;
            let config = config(&dirs);
            #[cfg(target_os = "android")]
            let config = {
                android::init(app.handle())?;
                android::Phone::of(app.handle()).config(config)?
            };
            // one window over the user's data: a second start brings the first window forward and ends, before it
            // opens anything
            #[cfg(desktop)]
            if single_instance(&config, &dirs) {
                app.handle()
                    .plugin(tauri_plugin_single_instance::init(|app, _, _| {
                        if let Some(w) = app.get_webview_window("main") {
                            let _ = w.unminimize();
                            let _ = w.set_focus();
                        }
                    }))?;
            }
            #[cfg(desktop)]
            app.handle().plugin(tauri_plugin_dialog::init())?;
            app.manage(setup(config, &api, window_routes(app.handle()))?);
            windows(app)
        })
}

/// The window of tauri.conf.json (`create: false` there), made here to give it what the config cannot say:
/// - its page may read the clipboard, for «لصق» of its own Arabic menu (ContextMenu.vue); the page is the app's alone,
///   by the content security policy and by [`stays`];
/// - it never leaves its page, and opens no other window: the link to the API's Swagger page and the addresses of
///   [`OUTSIDE`] open in the system's browser or mail program, any other address nowhere;
/// - on Windows, the colour it has until its page is drawn ([`ground`]).
fn windows<R: Runtime>(app: &App<R>) -> Result<(), Box<dyn std::error::Error>> {
    for window in &app.config().app.windows {
        let handle = app.handle().clone();
        let builder = WebviewWindowBuilder::from_config(app.handle(), window)?;
        #[cfg(windows)]
        let builder = builder.background_color(ground(system_is_light()));
        // a link pressed with Ctrl, Shift or the middle button
        #[cfg(desktop)]
        let builder = {
            let handle = handle.clone();
            builder.on_new_window(move |url, _| {
                open_outside(&handle, url);
                NewWindowResponse::Deny
            })
        };
        builder
            .enable_clipboard_access()
            .on_navigation(move |url| {
                let stays = stays(url, cfg!(debug_assertions));
                if !stays {
                    open_outside(&handle, url.clone());
                }
                stays
            })
            .build()?;
    }
    Ok(())
}

/// The page's ground (`--bg` in app/ui/src/style.css) in the light or the dark theme. WebView2 takes seconds to start on
/// a slow computer, and the window stood as a white sheet meanwhile, in the dark theme too. The theme is the system's, as
/// the page's is unless the person chose another (kept in the web view, unknown before it starts).
#[cfg(any(windows, test))]
fn ground(light: bool) -> tauri::window::Color {
    if light {
        tauri::window::Color(0xf6, 0xf4, 0xef, 0xff)
    } else {
        tauri::window::Color(0x14, 0x18, 0x1a, 0xff)
    }
}

/// Whether Windows' apps are light: `AppsUseLightTheme`, 1 (light) when it is not there, as Windows reads it.
#[cfg(windows)]
fn system_is_light() -> bool {
    const THEME: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
    winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
        .open_subkey(THEME)
        .and_then(|k| k.get_value::<u32, _>("AppsUseLightTheme"))
        .map_or(true, |v| v != 0)
}

/// Whether an address the window is sent to is its own page's.
fn stays(url: &Url, dev: bool) -> bool {
    let port = url.port().map_or_else(String::new, |p| format!(":{p}"));
    let origin = format!("{}://{}{port}", url.scheme(), url.host_str().unwrap_or(""));
    url.as_str() == "about:blank" || is_window(origin.as_bytes(), dev)
}

/// Whether `url` is the Swagger page of the loopback server listening on `port` (Settings' link to it).
fn is_docs(url: &Url, port: u16) -> bool {
    url.as_str() == format!("http://localhost:{port}{}/", talib_api::DOCS_PATH)
}

/// Opens `url` in the system's browser or mail program, when it is one of [`OUTSIDE`], or the Swagger page's and the
/// loopback server listens.
fn open_outside<R: Runtime>(app: &AppHandle<R>, url: Url) {
    let Some(state) = app.try_state::<AppState>().map(|s| s.inner().clone()) else {
        return;
    };
    #[cfg(target_os = "android")]
    let open = {
        let phone = android::Phone::of(app);
        move |url: &str| phone.open(url)
    };
    #[cfg(desktop)]
    let open = |url: &str| open::that_detached(url);
    tauri::async_runtime::spawn(async move {
        let known = OUTSIDE.contains(&url.as_str())
            || (state.loopback().address().await).is_some_and(|a| is_docs(&url, a.port()));
        if known && let Err(e) = open(url.as_str()) {
            eprintln!("talib: {url} is not opened: {e}");
        }
    });
}

/// The process's exit: success, or the error said on stderr.
fn exit_code(result: tauri::Result<()>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("talib: {e}");
            ExitCode::FAILURE
        }
    }
}

/// The program, until its window closes.
#[must_use]
pub fn run() -> ExitCode {
    let app = app(tauri::Builder::default(), Api::default(), dirs, config);
    exit_code(app.run(tauri::generate_context!()))
}

/// What Android's activity starts.
#[cfg(target_os = "android")]
#[tauri::mobile_entry_point]
fn start() {
    let _ = run();
}

#[cfg(test)]
mod tests {
    use std::net::{Ipv4Addr, TcpListener, TcpStream};
    use std::path::Path;
    use std::time::{Duration, Instant};

    use serde_json::Value;
    use talib_api::{ContentSource, Loopback};
    use talib_core::userdb::UserDb;
    use tauri::test::{mock_builder, mock_context, noop_assets};

    use super::*;

    // Android's web view gives no body to the scheme: its POSTs come by a command, and reach the same routes
    #[test]
    fn a_post_by_the_command_reaches_the_routes_with_its_body() {
        let api = OnceLock::new();
        let echo = |Json(v): Json<Value>| async move { (http::StatusCode::CREATED, Json(v)) };
        api.set(Router::new().route("/v1/echo", axum::routing::post(echo)))
            .unwrap();
        let ask = |path: &str, body: &str| {
            tauri::async_runtime::block_on(posted(&api, path, body.to_owned()))
        };
        let body = r#"{"q":"الأعمال"}"#;
        assert_eq!(ask("/v1/echo?a=1", body), (201, body.to_owned()));
        assert_eq!(ask("/v1/echo", "").0, 400);
        assert_eq!(ask("not a path", body).0, 400);
        let early =
            tauri::async_runtime::block_on(posted(&OnceLock::new(), "/v1/echo", body.into()));
        assert_eq!(early.0, 503);
    }

    fn get(api: &OnceLock<Router>, path: &str) -> (http::StatusCode, Value) {
        let req = http::Request::get(format!("talib://localhost{path}"))
            .body(Vec::new())
            .unwrap();
        let res = tauri::async_runtime::block_on(answer(api, req, false));
        (res.status(), serde_json::from_slice(res.body()).unwrap())
    }

    /// A content.db made from the schema, with one book.
    fn content_db(dir: &Path) -> PathBuf {
        let db = dir.join("content.db");
        let conn = rusqlite::Connection::open(&db).unwrap();
        talib_core::schema::Schema::load().create(&conn).unwrap();
        conn.execute_batch(
            "INSERT INTO author (id, name) VALUES (1, 'a'); INSERT INTO book (id, title, author_id) VALUES (1, 'كتاب', 1);",
        )
        .unwrap();
        db
    }

    /// The content and user.db given, as the E2E suites give them, in `dir`.
    fn given(dir: &Path) -> Config {
        std::fs::create_dir_all(dir.join("e2e")).unwrap();
        Config {
            content: ContentSource::Given {
                db: content_db(dir),
                index: None,
            },
            user_db: dir.join("e2e/user.db"),
        }
    }

    /// Runs the app's setup, as its event loop's start does, without the loop (the mock runtime's loop never ends).
    #[expect(
        deprecated,
        reason = "run_iteration is the one call that runs the setup and returns, on the mock runtime"
    )]
    fn launch(app: &mut App<tauri::test::MockRuntime>) {
        app.run_iteration(|_, _| {});
    }

    /// Asks `until` again until it holds, for at most ten seconds (the loopback server starts on the async runtime).
    fn wait(what: &str, mut until: impl FnMut() -> bool) {
        let end = Instant::now() + Duration::from_secs(10);
        while !until() {
            assert!(Instant::now() < end, "{what}: not within ten seconds");
            std::thread::yield_now();
        }
    }

    // the files come from talib-api's config; the app keeps one window only over its own user.db
    #[test]
    fn one_window_over_the_apps_own_user_db_only() {
        let dirs = Dirs {
            data: "/data".into(),
            local: "/local".into(),
            resources: "/res".into(),
        };
        let own = resolve(|_| None, &dirs);
        assert_eq!(own.user_db, PathBuf::from("/data/user.db"));
        assert!(single_instance(&own, &dirs));
        let other = Config {
            user_db: "/tmp/e2e/user.db".into(),
            ..own
        };
        assert!(!single_instance(&other, &dirs));
    }

    // the launch through Tauri (its mock runtime): the scheme answers a JSON 503 until the API is set up; then the
    // API serves the given content and user.db
    #[test]
    fn the_launch_sets_up_the_api_behind_the_scheme() {
        let tmp = tempfile::TempDir::new().unwrap();
        let api = Api::default();
        let (status, body) = get(&api, "/v1/status");
        assert_eq!(
            (status, body["error"].as_str()),
            (http::StatusCode::SERVICE_UNAVAILABLE, Some("starting"))
        );

        let config = given(tmp.path());
        let user_db = config.user_db.clone();
        let data = tmp.path().join("app");
        let d = Dirs {
            data: data.clone(),
            local: data.clone(),
            resources: tmp.path().join("res"),
        };
        let mut launched = app(
            mock_builder(),
            Arc::clone(&api),
            move |_| Ok(d.clone()),
            move |_| config.clone(),
        )
        .build(mock_context(noop_assets()))
        .unwrap();
        assert!(
            !user_db.exists() && !data.exists(),
            "nothing before the setup"
        );
        launch(&mut launched);
        assert!(user_db.is_file() && data.is_dir());
        let (status, body) = get(&api, "/v1/status");
        assert_eq!(status, http::StatusCode::OK);
        assert_eq!(
            (&body["content"], &body["user"]),
            (&Value::Bool(true), &Value::Bool(true))
        );
        let (status, body) = get(&api, "/v1/books/1");
        assert_eq!(
            (status, body["title"].as_str()),
            (http::StatusCode::OK, Some("كتاب"))
        );
        assert_eq!(get(&api, "/v1/books/2").0, http::StatusCode::NOT_FOUND);
        assert!(launched.try_state::<AppState>().is_some());
    }

    // the loopback server starts at launch when user.db says so; the API is set up once
    #[test]
    fn the_launch_starts_the_loopback_server_when_the_setting_says_so() {
        let tmp = tempfile::TempDir::new().unwrap();
        let port = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let config = given(tmp.path());
        let user = UserDb::open(&config.user_db).unwrap();
        Loopback {
            enabled: true,
            port,
        }
        .save(&user)
        .unwrap();
        drop(user);
        let api = OnceLock::new();
        let state = setup(config.clone(), &api, Router::new()).unwrap();
        wait("the loopback server", || {
            TcpStream::connect((Ipv4Addr::LOCALHOST, port)).is_ok()
        });
        let address = tauri::async_runtime::block_on(state.loopback().address());
        assert_eq!(address.map(|a| a.port()), Some(port));
        let again = setup(config, &api, Router::new());
        assert!(again.err().unwrap().to_string().contains("twice"));
        // off again: the port is let go of
        tauri::async_runtime::block_on(state.loopback().update(&state, |_| {
            Ok(Loopback {
                enabled: false,
                port,
            })
        }))
        .unwrap();
        assert!(TcpListener::bind((Ipv4Addr::LOCALHOST, port)).is_ok());
    }

    // off by default: no server at launch
    #[test]
    fn the_loopback_server_is_off_by_default() {
        let tmp = tempfile::TempDir::new().unwrap();
        let state = setup(given(tmp.path()), &OnceLock::new(), Router::new()).unwrap();
        // the start runs on the async runtime: once it has, nothing listens
        tauri::async_runtime::block_on(state.start_loopback()).unwrap();
        assert_eq!(
            tauri::async_runtime::block_on(state.loopback().address()),
            None
        );
    }

    // the window's page (tauri://localhost; http:// or https://tauri.localhost on Windows; the dev server in a debug
    // build) is another origin than the scheme: its fetch needs the answer to name its origin, and a JSON POST's
    // preflight answered. Any other page is refused with no CORS header. A request with no Origin gets no CORS
    // header. Windows reaches the scheme as http://talib.localhost.
    #[test]
    fn the_scheme_names_only_the_windows_own_origins() {
        let tmp = tempfile::TempDir::new().unwrap();
        let api = OnceLock::new();
        api.set(router(AppState::open(given(tmp.path())))).unwrap();
        let call = |method: &str, origin: Option<&str>, dev: bool| {
            let mut req = http::Request::builder()
                .method(method)
                .uri("talib://localhost/v1/settings");
            if let Some(o) = origin {
                req = req
                    .header(http::header::ORIGIN, o)
                    .header(http::header::ACCESS_CONTROL_REQUEST_METHOD, "POST");
            }
            tauri::async_runtime::block_on(answer(&api, req.body(Vec::new()).unwrap(), dev))
        };
        let no_cors = |res: &http::Response<Vec<u8>>| {
            res.headers()
                .keys()
                .all(|k| !k.as_str().starts_with("access-control-"))
        };
        let allowed = [
            ("tauri://localhost", false),
            ("http://tauri.localhost", false),
            ("https://tauri.localhost", false),
            ("http://localhost:1420", true),
        ];
        for (origin, dev) in allowed {
            let res = call("GET", Some(origin), dev);
            assert_eq!(res.status(), http::StatusCode::OK);
            assert_eq!(
                res.headers()[http::header::ACCESS_CONTROL_ALLOW_ORIGIN],
                origin
            );
            let res = call("OPTIONS", Some(origin), dev);
            assert_eq!(
                res.status(),
                http::StatusCode::NO_CONTENT,
                "{origin}: the preflight"
            );
            assert_eq!(
                res.headers()[http::header::ACCESS_CONTROL_ALLOW_ORIGIN],
                origin
            );
            assert_eq!(
                res.headers()[http::header::ACCESS_CONTROL_ALLOW_METHODS],
                "GET, POST"
            );
            assert_eq!(
                res.headers()[http::header::ACCESS_CONTROL_ALLOW_HEADERS],
                "content-type"
            );
        }
        let refused = [
            ("https://evil.example", true),
            ("null", true),
            ("http://localhost:1420", false),
            ("tauri://localhost.evil.example", true),
            ("http://tauri.localhost:8080", true),
            ("TAURI://LOCALHOST", true),
            ("http://localhost:1421", true),
        ];
        for (origin, dev) in refused {
            for method in ["GET", "OPTIONS", "POST"] {
                let res = call(method, Some(origin), dev);
                assert_eq!(
                    res.status(),
                    http::StatusCode::FORBIDDEN,
                    "{method} from {origin}"
                );
                assert!(no_cors(&res), "{method} from {origin}: {:?}", res.headers());
                let body: Value = serde_json::from_slice(res.body()).unwrap();
                assert_eq!(body["error"], "forbidden_origin");
            }
        }
        let res = call("GET", None, true);
        assert_eq!(res.status(), http::StatusCode::OK);
        assert!(no_cors(&res), "{:?}", res.headers());
        assert_eq!(
            call("OPTIONS", None, true).status(),
            http::StatusCode::METHOD_NOT_ALLOWED,
            "no preflight, no CORS"
        );
        // Windows: the scheme as http://talib.localhost, the window as http(s)://tauri.localhost
        let req = http::Request::get("http://talib.localhost/v1/settings")
            .header(http::header::ORIGIN, "https://tauri.localhost")
            .body(Vec::new())
            .unwrap();
        let res = tauri::async_runtime::block_on(answer(&api, req, false));
        assert_eq!(res.status(), http::StatusCode::OK);
        assert_eq!(
            res.headers()[http::header::ACCESS_CONTROL_ALLOW_ORIGIN],
            "https://tauri.localhost"
        );
    }

    /// The CSP's directives, each with its sources.
    fn csp_directives(csp: &str) -> std::collections::BTreeMap<&str, Vec<&str>> {
        csp.split(';')
            .filter_map(|d| {
                let mut words = d.split_whitespace();
                Some((words.next()?, words.collect()))
            })
            .collect()
    }

    // the window's Content-Security-Policy (tauri.conf.json) lets its fetch reach the API's scheme (talib:, and
    // http://talib.localhost on Windows) and nothing remote but GitHub's list of the releases (update.ts); the window
    // is granted no core permission (the app has no command: everything goes through the scheme); the app builds with
    // that config
    #[test]
    fn the_window_reaches_the_scheme_and_nothing_remote_but_the_releases() {
        let context: tauri::Context<tauri::test::MockRuntime> =
            tauri::generate_context!(test = true);
        let csp = context
            .config()
            .app
            .security
            .csp
            .as_ref()
            .map(ToString::to_string)
            .unwrap();
        let directives = csp_directives(&csp);
        for api in ["talib:", "http://talib.localhost"] {
            assert!(directives["connect-src"].contains(&api), "the API's {api}");
        }
        for (directive, sources) in &directives {
            for s in sources {
                if (*directive, *s) == ("connect-src", "https://api.github.com") {
                    continue;
                }
                assert!(
                    !s.starts_with("https:") && !s.contains('*'),
                    "{directive} {s}: remote"
                );
            }
        }
        assert_eq!(directives["default-src"], ["'self'"]);
        assert_eq!(directives["script-src"], ["'self'"]);
        let capability = std::fs::read_to_string(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("capabilities/default.json"),
        )
        .unwrap();
        let capability: Value = serde_json::from_str(&capability).unwrap();
        assert_eq!(capability["permissions"], serde_json::json!([]));
        // the app builds with that config and launches, its window made
        let tmp = tempfile::TempDir::new().unwrap();
        let config = given(tmp.path());
        let d = Dirs {
            data: tmp.path().join("app"),
            local: tmp.path().join("app"),
            resources: tmp.path().join("res"),
        };
        let mut launched = app(
            mock_builder(),
            Api::default(),
            move |_| Ok(d.clone()),
            move |_| config.clone(),
        )
        .build(context)
        .unwrap();
        launch(&mut launched);
        assert!(launched.get_webview_window("main").is_some(), "the window");
    }

    // the window stays on its own page; it opens elsewhere, in the system's browser, only the Swagger page of the loopback
    // server that listens, and the addresses the page names
    #[test]
    fn the_window_never_leaves_its_page() {
        let url = |s: &str| Url::parse(s).unwrap();
        for own in [
            "tauri://localhost/#/node/7",
            "tauri://localhost",
            "http://tauri.localhost/",
            "https://tauri.localhost/index.html",
            "about:blank",
        ] {
            assert!(stays(&url(own), false), "{own}");
        }
        assert!(stays(&url("http://localhost:1420/#/books"), true));
        for other in [
            "http://localhost:1420/",
            "http://localhost:28462/docs/",
            "http://127.0.0.1:28462/docs/",
            "https://evil.example/",
            "tauri://localhost.evil.example/",
            "file:///etc/passwd",
        ] {
            assert!(!stays(&url(other), false), "{other}");
        }
        assert!(is_docs(&url("http://localhost:28462/docs/"), 28462));
        for other in [
            "http://localhost:28463/docs/",
            "http://localhost:28462/v1/settings",
            "http://localhost:28462/docs/../v1/status",
            "http://localhost.evil.example:28462/docs/",
            "https://localhost:28462/docs/",
        ] {
            assert!(!is_docs(&url(other), 28462), "{other}");
        }
        // an address is compared as the web view gives it, and is the one the page names
        let named = include_str!("../../ui/src/outside.ts");
        for outside in OUTSIDE {
            assert_eq!(url(outside).as_str(), outside);
            assert!(!stays(&url(outside), false), "{outside}");
            let address = outside.trim_start_matches("mailto:");
            assert!(named.contains(&format!("\"{address}\"")), "{address}");
        }
    }

    // until the page is drawn the window has the page's own ground, the light theme's or the dark one's
    #[test]
    fn the_ground_before_the_page_is_the_pages() {
        let css = include_str!("../../ui/src/style.css");
        let bg: Vec<&str> = css
            .lines()
            .filter_map(|l| l.trim().strip_prefix("--bg: ")?.strip_suffix(';'))
            .collect();
        for (light, theme) in [(true, bg[0]), (false, bg[1])] {
            let tauri::window::Color(r, g, b, a) = ground(light);
            assert_eq!(
                (format!("#{r:02x}{g:02x}{b:02x}").as_str(), a),
                (theme, 255)
            );
        }
    }

    // the process says why it failed, and exits with a failure
    #[test]
    fn exit_code_says_failure() {
        assert_eq!(exit_code(Ok(())), ExitCode::SUCCESS);
        assert_eq!(
            exit_code(Err(tauri::Error::FailedToReceiveMessage)),
            ExitCode::FAILURE
        );
    }
}
