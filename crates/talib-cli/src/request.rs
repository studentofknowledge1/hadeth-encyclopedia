//! `talib-cli get` and `talib-cli post`: one request through the `/v1` API (crates/talib-api) in process, on the
//! router the app serves behind its URI scheme; no port. The state is built as the app's shell builds it, from a
//! [`Config`] that names the files.

use std::fmt::Write;
use std::path::{Path, PathBuf};

use http::Method;
use talib_api::{AppState, Config, ContentSource, dispatch, router};

/// The user.db when none is given: an empty one in memory, gone with the process.
const IN_MEMORY: &str = ":memory:";

/// The files a request reads: content.db and its search index if named (no content if not: the user's data alone),
/// and user.db (an empty one in memory if not).
#[must_use]
pub fn config(db: Option<&Path>, index: Option<&Path>, user_db: Option<&Path>) -> Config {
    Config {
        content: db.map_or(ContentSource::None, |db| ContentSource::Given {
            db: db.to_path_buf(),
            index: index.map(Path::to_path_buf),
        }),
        user_db: user_db.map_or_else(|| PathBuf::from(IN_MEMORY), Path::to_path_buf),
    }
}

/// A route as a request target: every byte a URI may not hold as it is (a space, a letter outside ASCII) is
/// percent-encoded; `%` is kept, so a route already encoded passes unchanged.
#[must_use]
pub fn encode(route: &str) -> String {
    const KEPT: &[u8] = b"-._~!$&'()*+,;=:@/?%";
    let mut out = String::with_capacity(route.len());
    for b in route.bytes() {
        if b.is_ascii_alphanumeric() || KEPT.contains(&b) {
            out.push(char::from(b));
        } else {
            // writing to a String does not fail
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}

/// The request to `route` (its path and query): a GET, or a POST of the JSON `body`.
///
/// # Errors
/// A message when the route does not start with `/` or is no URI once encoded.
pub fn request(
    method: Method,
    route: &str,
    body: Option<&str>,
) -> Result<http::Request<Vec<u8>>, String> {
    if !route.starts_with('/') {
        return Err(format!("the route starts with /, as /v1/status: {route}"));
    }
    let mut req = http::Request::builder().method(method).uri(encode(route));
    if body.is_some() {
        req = req.header(http::header::CONTENT_TYPE, "application/json");
    }
    req.body(body.unwrap_or_default().as_bytes().to_vec())
        .map_err(|e| {
            // a request target holds at most 64 kB: a long route is named by its start
            let start: String = route.chars().take(80).collect();
            format!("the route is no URI ({e}; {} bytes): {start}…", route.len())
        })
}

/// Sends `req` through the router of a state opened on `config`, once its search index (when one is named) has
/// opened or failed, so a search finds it. Gives the answer, and the time the router took to answer in milliseconds
/// (the files already open: a search's own time; the state closed after it).
///
/// # Errors
/// A message when the async runtime cannot start.
pub fn send(
    config: Config,
    req: http::Request<Vec<u8>>,
) -> Result<(http::Response<Vec<u8>>, f64), String> {
    // with its drivers: a route may listen on a port (the loopback server turned on through `/v1/settings`)
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| format!("the async runtime: {e}"))?;
    Ok(runtime.block_on(async {
        let state = AppState::open(config);
        ready(&state).await;
        let api = router(state.clone());
        let t0 = std::time::Instant::now();
        let res = dispatch(Some(api), req).await;
        let ms = millis(t0.elapsed());
        // the state is dropped after the timing: with the router as its last holder, the router's drop freed the
        // search index (about 35 ms) inside the route's time
        drop(state);
        (res, ms)
    }))
}

/// A time in milliseconds, as `--timing` gives it.
fn millis(elapsed: std::time::Duration) -> f64 {
    elapsed.as_secs_f64() * 1000.0
}

/// Waits until the search index is no longer opening (it opens in a background thread after content.db).
async fn ready(state: &AppState) {
    // subscribed before the first look: a change between the look and the wait is not missed
    let mut changed = state.watch();
    while state.opened().search_pending {
        if changed.changed().await.is_err() {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    fn answer(
        config: Config,
        method: Method,
        route: &str,
        body: Option<&str>,
    ) -> (u16, serde_json::Value) {
        let (res, _) = send(config, request(method, route, body).unwrap()).unwrap();
        (
            res.status().as_u16(),
            serde_json::from_slice(res.body()).unwrap(),
        )
    }

    #[test]
    fn a_route_is_percent_encoded_where_a_uri_needs_it_only() {
        assert_eq!(encode("/v1/books/1?x=1,2&y=a"), "/v1/books/1?x=1,2&y=a");
        assert_eq!(
            encode("/v1/attribute-nodes?tag=آية"),
            "/v1/attribute-nodes?tag=%D8%A2%D9%8A%D8%A9"
        );
        assert_eq!(encode("/v1/x?t=a b#c"), "/v1/x?t=a%20b%23c");
        assert_eq!(encode("/v1/x?t=%D8%A2"), "/v1/x?t=%D8%A2");
        assert!(
            request(Method::GET, "v1/status", None)
                .unwrap_err()
                .contains("starts with /")
        );
        let long = format!("/v1/nodes/cards?ids={}", "1,".repeat(40_000));
        let err = request(Method::GET, &long, None).unwrap_err();
        assert!(err.contains("80020 bytes") && err.len() < 200, "{err}");
        let post = request(Method::POST, "/v1/search", Some("{}")).unwrap();
        assert_eq!(
            post.headers()[http::header::CONTENT_TYPE],
            "application/json"
        );
        assert_eq!(post.body(), b"{}");
    }

    // `--timing` reads in milliseconds; only the full-data timing test checked the unit before
    #[test]
    fn the_time_a_route_took_is_given_in_milliseconds() {
        use std::time::Duration;
        assert!((millis(Duration::from_micros(1_500)) - 1.5).abs() < 1e-9);
        assert!((millis(Duration::from_secs(2)) - 2_000.0).abs() < 1e-9);
    }

    // through the real router on a small content.db: an answer, a 404 with the API's error, a POST to user.db (in
    // memory when none is named, in the file when one is)
    #[test]
    fn a_request_goes_through_the_router_on_the_files_named() {
        let tmp = tempfile::TempDir::new().unwrap();
        let db = content_db(tmp.path());
        let (status, book) = answer(
            config(Some(&db), None, None),
            Method::GET,
            "/v1/books/1",
            None,
        );
        assert_eq!((status, book["title"].as_str()), (200, Some("كتاب")));
        let (status, err) = answer(
            config(Some(&db), None, None),
            Method::GET,
            "/v1/books/2",
            None,
        );
        assert_eq!((status, err["error"].as_str()), (404, Some("not_found")));
        assert!(err["message"].is_string());

        let new = Some(r#"{"name": "فوائد"}"#);
        let (status, _) = answer(
            config(Some(&db), None, None),
            Method::POST,
            "/v1/user/categories",
            new,
        );
        assert!((200..300).contains(&status), "{status}");
        let user = tmp.path().join("user.db");
        assert!(!user.exists(), "no user.db named, none written");
        let (status, _) = answer(
            config(Some(&db), None, Some(&user)),
            Method::POST,
            "/v1/user/categories",
            new,
        );
        assert!((200..300).contains(&status), "{status}");
        let (_, categories) = answer(
            config(Some(&db), None, Some(&user)),
            Method::GET,
            "/v1/user/categories",
            None,
        );
        assert_eq!(categories.as_array().map(Vec::len), Some(1), "{categories}");
    }

    // the loopback server turned on through the command line: the setting is kept in user.db for the app (the server
    // itself ends with the command); a port taken is the API's 409. It panicked before: the runtime had no IO driver
    #[test]
    fn the_loopback_setting_is_changed_through_the_command_line() {
        let tmp = tempfile::TempDir::new().unwrap();
        let user = tmp.path().join("user.db");
        let free = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = free.local_addr().unwrap().port();
        let on = format!(r#"{{"loopback": {{"enabled": true, "port": {port}}}}}"#);
        let (status, err) = answer(
            config(None, None, Some(&user)),
            Method::POST,
            "/v1/settings",
            Some(&on),
        );
        assert_eq!(
            (status, err["error"].as_str()),
            (409, Some("conflict")),
            "the port is taken"
        );
        drop(free);
        let (status, body) = answer(
            config(None, None, Some(&user)),
            Method::POST,
            "/v1/settings",
            Some(&on),
        );
        assert_eq!(status, 200, "{body}");
        let (_, body) = answer(
            config(None, None, Some(&user)),
            Method::GET,
            "/v1/settings",
            None,
        );
        assert_eq!(
            body["loopback"],
            serde_json::json!({"enabled": true, "port": port, "running": false}),
            "kept for the app; nothing listens once the command has ended"
        );
    }

    // the time given is the route's own: `/v1/status` reads a few flags, while freeing the real index took 35 ms of it
    // when the router was the state's last holder
    #[test]
    #[ignore = "needs content.db and the index (TALIB_CONTENT_DB, TALIB_INDEX_DIR)"]
    fn the_timing_leaves_out_closing_the_index() {
        let var = |k: &str| PathBuf::from(std::env::var(k).expect(k));
        let (db, index) = (var("TALIB_CONTENT_DB"), var("TALIB_INDEX_DIR"));
        let req = || request(Method::GET, "/v1/status", None).unwrap();
        let best = (0..3)
            .map(|_| send(config(Some(&db), Some(&index), None), req()).unwrap())
            .map(|(res, ms)| {
                let status: serde_json::Value = serde_json::from_slice(res.body()).unwrap();
                assert_eq!(status["search"], true, "{status}");
                ms
            })
            .fold(f64::INFINITY, f64::min);
        assert!(best < 5.0, "/v1/status took {best:.1} ms");
    }

    // with an index named, the request is sent once the index has opened (in the background, after content.db): the
    // search is there for it
    #[test]
    fn a_request_waits_until_the_index_named_has_opened() {
        let tmp = tempfile::TempDir::new().unwrap();
        let db = content_db(tmp.path());
        // the toy index's five texts, as hadith paragraphs of the book
        let conn = rusqlite::Connection::open(&db).unwrap();
        for i in 0..5_i64 {
            conn.execute(
                "INSERT INTO node (id, book_id, parent_id, sibling_ord, is_leaf, is_paragraph, part_num, page_num)
                 VALUES (?1, 1, 0, ?2, 1, 1, 1, 1)",
                [10 + i, i],
            )
            .unwrap();
            conn.execute("INSERT INTO hadith (node_id) VALUES (?1)", [10 + i])
                .unwrap();
        }
        drop(conn);
        let index = tmp.path().join("index");
        talib_core::search::tantivy_index::build(&index, &talib_core::search::testdata::toy(), 5)
            .unwrap();
        let (status, st) = answer(
            config(Some(&db), Some(&index), None),
            Method::GET,
            "/v1/status",
            None,
        );
        assert_eq!(
            (status, &st["search"]),
            (200, &serde_json::json!(true)),
            "{st}"
        );
    }

    // a content.db that does not open: no content, the API says so
    #[test]
    fn a_missing_content_db_is_the_apis_no_content() {
        let tmp = tempfile::TempDir::new().unwrap();
        let (status, err) = answer(
            config(Some(&tmp.path().join("none.db")), None, None),
            Method::GET,
            "/v1/books/1",
            None,
        );
        assert_eq!((status, err["error"].as_str()), (503, Some("no_content")));
    }

    // no content.db named: the user's data is there, the content's routes say there is none
    #[test]
    fn with_no_content_db_the_users_data_is_served_alone() {
        let tmp = tempfile::TempDir::new().unwrap();
        let user = tmp.path().join("user.db");
        let new = Some(r#"{"name": "فوائد"}"#);
        let mine = || config(None, None, Some(&user));
        let (status, _) = answer(mine(), Method::POST, "/v1/user/categories", new);
        assert!((200..300).contains(&status), "{status}");
        let (status, all) = answer(mine(), Method::GET, "/v1/user/export", None);
        assert_eq!(
            (status, all["categories"][0]["name"].as_str()),
            (200, Some("فوائد"))
        );
        let (status, err) = answer(mine(), Method::GET, "/v1/books/1", None);
        assert_eq!((status, err["error"].as_str()), (503, Some("no_content")));
    }
}
