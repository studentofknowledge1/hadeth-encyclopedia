//! The query-plan guard over the SQL the code runs: every route of routes-golden.csv (the golden
//! routes of the window, e2e/routes/routes-golden-SIT.robot) is asked of the router, the one way into the app and
//! `talib-cli get`, on the real `content.db` (TALIB_CONTENT_DB) with a statement trace on its connection; then every
//! distinct statement it ran, with the values it was bound to, is planned, and none may read a whole table.
//! Ignored by default (needs the data):
//!
//!   TALIB_CONTENT_DB=$PWD/data/content.db cargo test -p talib-api --release --test query_plans_real -- --ignored
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "../../talib-core/tests/support/plans.rs"]
mod plans;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use axum::body::Body;
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use rusqlite::trace::{TraceEvent, TraceEventCodes};
use talib_api::{AppState, Config, ContentSource, router};
use talib_core::content::ContentDb;
use tower::ServiceExt;

const ROUTES: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../e2e/resources/data-driven-resources/routes-golden.csv"
);

/// Statements allowed to read a whole table: (a fragment of the statement's text, the plan line), with the reason.
/// Row counts and times are of the content.db of December 2026.
const MAY_SCAN: &[(&str, &str)] = &[
    // the routes that answer a whole list, or a total over it: reading every row is the work
    ("FROM book WHERE narrators_count IS NOT NULL", "SCAN book"), // /v1/books/narrator-counts: every book (245)
    ("FROM critic ORDER BY id", "SCAN critic"),                   // /v1/critics
    ("FROM critic WHERE scholar_id IS NOT NULL", "SCAN critic"), // /v1/critics/scholars: every critic,
    (
        "FROM critic_say_critic WHERE critic_id IS NOT NULL",
        "SCAN critic_say_critic",
    ), // and every link of a saying to one, counted
    ("FROM jarh_term ORDER BY id", "SCAN jarh_term"),            // /v1/jarh-terms
    ("FROM judgment_scholar ORDER BY id", "SCAN judgment_scholar"), // /v1/judgments/scholars
    ("FROM proverb ORDER BY id", "SCAN proverb"),                // /v1/proverbs
    ("FROM service_kind ORDER BY bit", "SCAN service_kind"),     // the kinds of service (22)
    ("SELECT DISTINCT id / ?1 FROM proverb", "SCAN proverb"), // /v1/proverbs: the books the 105 proverbs are of
    // what is searched by its words: read whole once, at the first search, and kept
    (
        "x.\"narrator_id\" FROM \"chain_tree\" x ORDER BY x.id",
        "SCAN x",
    ), // /v1/trees/asaned/search: the names of the chains (797,473 items), 0.3 s
    (
        "x.parent_id, NULL FROM \"subject\" x ORDER BY x.id",
        "SCAN x",
    ), // /v1/trees/subject/search: the topics (21,994)
    (
        "WHERE n.id IN (SELECT hadith_id FROM compound_matn) ORDER BY n.id",
        "SCAN compound_matn USING COVERING INDEX ix_compound_matn_hadith_id",
    ), // /v1/hadith/compound?q=: the 16,525 texts
    (
        "FROM index_kind ORDER BY",
        "SCAN index_kind USING INDEX ix_index_kind_parent_id",
    ), // /v1/index-kinds (9)
    (
        "has_narrations = 1) FROM narrator",
        "SCAN narrator USING COVERING INDEX ix_narrator_is_narrator_has_narrations_name",
    ), // /v1/narrators/totals: counts every narrator
    (
        "FROM expression_saying WHERE scholar_id IS NOT NULL GROUP BY scholar_id",
        "SCAN expression_saying USING COVERING INDEX sqlite_autoindex_expression_saying_1",
    ), // /v1/topics/scholars: every saying (269), counted by scholar
    // lookups by a column no index leads with, on small tables; an index would be a schema change for under 2 ms
    ("FROM book WHERE compiler_id = ?1", "SCAN book"), // /v1/narrators/{id} (its grade): 245 books, 0.03 ms
    (
        "WHERE s.scholar_id = ?1 ORDER BY s.topic_node_id",
        "SCAN s USING COVERING INDEX sqlite_autoindex_expression_saying_1",
    ), // /v1/topics/scholars/{scholar}: 269 sayings, 0.06 ms
    (
        "FROM narrator_relation WHERE type_id = ?1 GROUP BY first_id",
        "SCAN narrator_relation USING INDEX ix_narrator_relation_first_id",
    ), // /v1/relation-types/{type}/narrators: 19,951 relations, 1.5 ms; an index on (type_id, first_id) would make it a search
];

/// The statements the traced connection ran: (the text as prepared, the text with its bound values).
static RAN: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());

fn record(event: TraceEvent<'_>) {
    if let TraceEvent::Stmt(stmt, _) = event {
        let text = stmt.sql().into_owned();
        let expanded = stmt.expanded_sql().unwrap_or_else(|| text.clone());
        ran().push((text, expanded));
    }
}

fn ran() -> std::sync::MutexGuard<'static, Vec<(String, String)>> {
    RAN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The routes of routes-golden.csv: the third field of every row but the header. A field is quoted when it holds a
/// comma; no field holds a quote.
fn golden_routes() -> Vec<String> {
    let csv = std::fs::read_to_string(ROUTES).expect("routes-golden.csv");
    csv.lines()
        .skip(1)
        .filter(|l| !l.trim().is_empty())
        .map(|line| {
            let mut fields = Vec::new();
            let mut field = String::new();
            let mut quoted = false;
            for c in line.chars() {
                match c {
                    '"' => quoted = !quoted,
                    ',' if !quoted => fields.push(std::mem::take(&mut field)),
                    _ => field.push(c),
                }
            }
            fields.push(field);
            assert_eq!(fields.len(), 3, "not 3 fields: {line}");
            fields.swap_remove(2)
        })
        .collect()
}

/// A route as a request target: the bytes outside ASCII (an Arabic query value) percent-encoded.
fn encode(route: &str) -> String {
    route
        .bytes()
        .map(|b| {
            if b.is_ascii_graphic() {
                char::from(b).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

#[test]
fn the_csv_reader_keeps_a_quoted_comma() {
    let routes = golden_routes();
    assert!(routes.len() >= 78, "{} routes", routes.len());
    assert!(routes.contains(&"/v1/nodes/texts?ids=6983,6982".to_owned()));
    assert!(routes.contains(&"/v1/books/1".to_owned()));
    assert_eq!(
        encode("/v1/attribute-nodes?tag=آية&value=1"),
        "/v1/attribute-nodes?tag=%D8%A2%D9%8A%D8%A9&value=1"
    );
}

#[tokio::test]
#[ignore = "needs a content.db (TALIB_CONTENT_DB)"]
async fn the_statements_of_the_golden_routes_never_scan_a_table() {
    let path = std::env::var("TALIB_CONTENT_DB").expect("TALIB_CONTENT_DB");
    let dir = tempfile::TempDir::new().unwrap();
    let state = AppState::open(Config {
        content: ContentSource::Given {
            db: path.clone().into(),
            index: None,
        },
        user_db: dir.path().join("user.db"),
    });
    // the pool's one connection, traced: the requests run one after another, so each leases that same connection
    // (the pool opens another only while one is out); each must add to the trace, or it ran elsewhere
    state
        .with_content(|c| {
            c.trace_v2(TraceEventCodes::SQLITE_TRACE_STMT, Some(record));
            Ok(())
        })
        .await
        .unwrap();
    let app = router(state.clone());
    let routes = golden_routes();
    for route in &routes {
        let before = ran().len();
        let req = Request::get(encode(route)).body(Body::empty()).unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let body = res.into_body().collect().await.unwrap().to_bytes();
        assert_eq!(
            status,
            StatusCode::OK,
            "{route}: {}",
            String::from_utf8_lossy(&body)
        );
        assert!(ran().len() > before, "{route}: no statement traced");
    }
    state
        .with_content(|c| {
            c.trace_v2(TraceEventCodes::empty(), None);
            Ok(())
        })
        .await
        .unwrap();
    let traced = std::mem::take(&mut *ran());

    // every distinct statement as prepared, with every distinct set of values it ran with
    let mut statements: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (text, expanded) in traced {
        statements.entry(text).or_default().insert(expanded);
    }
    let conn = ContentDb::open(Path::new(&path)).unwrap().into_connection();
    let mut bad = BTreeSet::new();
    let mut used = BTreeSet::new();
    let mut planned = 0;
    for (text, runs) in &statements {
        for expanded in runs {
            planned += 1;
            for line in plans::full_scans(&conn, expanded, &plans::plan(&conn, expanded)) {
                match MAY_SCAN
                    .iter()
                    .position(|(fragment, scan)| text.contains(fragment) && line == *scan)
                {
                    Some(i) => {
                        used.insert(i);
                    }
                    None => {
                        bad.insert(format!("{line}\n  in: {text}"));
                    }
                }
            }
        }
    }
    println!(
        "{} routes ran {} distinct statements, {planned} with distinct values; every one planned",
        routes.len(),
        statements.len()
    );
    // a trace that recorded nothing would pass any plan
    assert!(
        statements.len() >= routes.len(),
        "only {} statements traced",
        statements.len()
    );
    let stale: Vec<_> = (0..MAY_SCAN.len())
        .filter(|i| !used.contains(i))
        .map(|i| MAY_SCAN[i])
        .collect();
    assert!(stale.is_empty(), "allowed scans no route made: {stale:?}");
    assert!(
        bad.is_empty(),
        "full scans:\n{}",
        bad.into_iter().collect::<Vec<_>>().join("\n")
    );
}
