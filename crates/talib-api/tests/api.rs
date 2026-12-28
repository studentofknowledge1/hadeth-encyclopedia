//! The API through its router in memory (`oneshot`), and the loopback server on a real socket; over a small
//! content.db made from the schema, a toy search index, and user.db in a temporary folder.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;
use std::net::{Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use http::{Method, Request, StatusCode, header};
use http_body_util::BodyExt;
use rusqlite::Connection;
use serde_json::{Value, json};
use talib_api::guard::guarded;
use talib_api::{
    ApiError, AppState, Config, ContentSource, DOCS_PATH, Loopback, OPENAPI_PATH, router,
};
use talib_core::text::{Dictionary, TextCodec};
use talib_core::userdb::UserDb;
use tempfile::TempDir;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tower::ServiceExt;

// ---------- fixtures ----------

/// A content.db made from the schema, with a few rows; its texts packed as the real data's (a raw dictionary).
fn content_db(dir: &Path) -> PathBuf {
    let db = dir.join("content.db");
    let conn = Connection::open(&db).unwrap();
    // rows of a few tables only: what they point to is not all there
    conn.execute_batch("PRAGMA foreign_keys = OFF").unwrap();
    talib_core::schema::Schema::load().create(&conn).unwrap();
    let raw = "باب حدثنا قال رسول الله صلى الله عليه وسلم "
        .repeat(4)
        .into_bytes();
    let mut codec = TextCodec::new(&Dictionary::from_bytes(raw.clone())).unwrap();
    let mut t = |s: &str| codec.encode(s).unwrap();
    conn.execute(
        "INSERT INTO _dict (tbl, col, version, sha256, bytes) VALUES ('node', 'content', 1, '', ?1)",
        [&raw],
    )
    .unwrap();
    conn.execute_batch(
        "INSERT INTO author (id, name, short_name, death_year) VALUES (1, 'a', 'a', 100);
         INSERT INTO book (id, title, author_id, print1_edition, narrators_count) VALUES (1, 'كتاب', 1, 'ط1', 3);
         INSERT INTO hadith (node_id, numbering_print1) VALUES (10, '1');
         INSERT INTO service_kind (bit, code, original_column) VALUES (0, 'takhreej', 'Takhreg'), (7, 'sharh', 'Sharh');
         INSERT INTO narrator (id, name, short_name, is_narrator, has_narrations) VALUES (1, 'أبو هريرة', '', 1, 1);
         INSERT INTO subject (id, title, parent_id) VALUES (1, 'الإيمان', 0), (2, 'الشعب', 1);
         INSERT INTO subject_hit (subject_id, node_id) VALUES (2, 10);
         INSERT INTO narrator_relation (first_id, second_id, say_id, type_id, is_teacher) VALUES (1, 0, 1, 5, 0),
           (4, 1, NULL, 6, 1);
         INSERT INTO expression_saying (topic_node_id, scholar_id, service_node_id, link_id) VALUES (5, 7, 10, 1);
         INSERT INTO compound_matn (id, hadith_id) VALUES (1, 10);
         INSERT INTO jarh_term (id, text, sort, is_taqrib) VALUES (1, 'ثقة', 1, 0);
         INSERT INTO narrator_jarh (narrator_id, term_id, say_id) VALUES (1, 1, NULL);
         INSERT INTO narrator_teacher (student_id, teacher_id, hadiths_count) VALUES (1, 2, 1);
         INSERT INTO isnad_narrator (isnad_id, pos, narrator_id) VALUES (5, 1, 2), (5, 2, 1);
         INSERT INTO hadith_isnad (hadith_id, isnad_id, isnad_kind, tahdith_chain_id) VALUES (10, 5, 1, 0);
         INSERT INTO tahdith_chain_item (chain_id, pos, narrator_id, form_id) VALUES (0, 1, 2, 323), (0, 2, 1, NULL);
         INSERT INTO tahdith_form (id, name) VALUES (323, 'حدثنا');",
    )
    .unwrap();
    conn.execute(
        "INSERT INTO node (id, book_id, parent_id, sibling_ord, is_leaf, is_paragraph, content, tarf, part_num, page_num,
           services_mask) VALUES (10, 1, 0, 1, 1, 1, ?1, ?2, 1, 5, 129), (11, 1, 0, 2, 1, 1, NULL, ?3, 1, 6, NULL)",
        rusqlite::params![t("حدثنا"), t("باب &quot;الإيمان&quot; &amp; &lt;غيره&gt;"), t("باب")],
    )
    .unwrap();
    conn.execute("UPDATE book SET summary = ?1 WHERE id = 1", [t("ملخص")])
        .unwrap();
    // the same hadith in two books
    conn.execute(
        "INSERT INTO node (id, book_id, parent_id, sibling_ord, is_leaf, is_paragraph, content, part_num, page_num)
         VALUES (30, 2, 0, 1, 1, 1, ?1, 2, 7), (31, 3, 0, 1, 1, 1, ?1, 3, 8)",
        [t("حدثنا <متن>قال</متن>")],
    )
    .unwrap();
    conn.execute_batch(
        "INSERT INTO hadith (node_id, numbering_print1) VALUES (30, '4'), (31, '9 ');
         INSERT INTO takhreej (hadith_id, seq, group_id) VALUES (30, 1, 9), (31, 1, 9);
         INSERT INTO matn_comparison_note (id, text) VALUES (9, 'بمثله.');",
    )
    .unwrap();
    let compared = talib_core::matn_comparison::Pair {
        slave: Some(31),
        note: Some(9),
        sort: Some(18),
    };
    conn.execute(
        "INSERT INTO matn_comparison (master_id, pairs) VALUES (30, ?1)",
        [talib_core::matn_comparison::pack(&[compared])],
    )
    .unwrap();
    // a row or two for each read of GETS, so that each answers something (fixture-answers.json)
    conn.execute_batch(
        "INSERT INTO ayah_service (ayah_id, service_node_id) VALUES (1192, 10);
         INSERT INTO ayah_qiraat_service (ayah_id, service_node_id) VALUES (1192, 11);
         INSERT INTO category (id, name, parent_id, sibling_ord) VALUES (1, 'كتب الحديث', 0, 1), (2, 'الصحاح', 1, 1);
         INSERT INTO book_category (id, book_id, category_id) VALUES (1, 1, 2);
         INSERT INTO node_page (node_id, page_seq, part_num, page_num) VALUES (10, 1, 1, 5);
         INSERT INTO critic (id, scholar_id, scholar_name) VALUES (1, 1, 'ابن معين');
         INSERT INTO critic_say_critic (say_id, critic_id, seq) VALUES (1, 1, 1);
         INSERT INTO critic_say_source (say_id, service_node_id, link_id, is_hadith_node) VALUES (1, 10, 7, 0);
         INSERT INTO takhreej (hadith_id, seq, group_id, compound_matn_id) VALUES (10, 1, 3, 4), (13, 1, 3, 0);
         INSERT INTO compound_matn (id, hadith_id) VALUES (4, 10);
         INSERT INTO matn_group_member (hadith_id, seq, group_id) VALUES (10, 1, 1), (12, 2, 1);
         INSERT INTO judgment_scholar (id, name) VALUES (1, 'الألباني');
         INSERT INTO judgment_hadith (judgment_id, hadith_id) VALUES (2, 10);
         INSERT INTO judgment_source (judgment_id, service_node_id, is_hadith_node) VALUES (2, 10, 1);
         INSERT INTO isnad (id, hadiths_count) VALUES (5, 1);
         INSERT INTO hadith_service (hadith_id, seq, service_node_id, type_id) VALUES (10, 1, 11, 1), (10, 2, 11, 8),
           (13, 1, 11, 6);
         INSERT INTO lexicon_description (lexicon_id, item_id, service_node_id) VALUES (1, 71, 11);
         INSERT INTO index_kind (id, title, parent_id, sibling_ord, tag) VALUES (1, 'الأعلام', 0, 1, 'علم');
         INSERT INTO index_item (id, title, index_id) VALUES (1, 'زيد', 1);
         INSERT INTO narrator_relation_type (id, text, parent_id, sibling_ord) VALUES (5, 'أخ', 0, 1);
         INSERT INTO expression_hit (topic_node_id, hit_id) VALUES (5, 10);
         INSERT INTO controversy_service (topic_node_id, service_node_id) VALUES (5, 11);
         INSERT INTO narrator_biography_source (narrator_id, service_node_id) VALUES (1, 11);
         INSERT INTO narrator_name_form (id, narrator_id, text, frequency, form_text_id) VALUES (1, 1, 'أبو هريرة', 3, 1);
         INSERT INTO narrator_name_form (id, narrator_id, text, text_shape, frequency, form_text_id) VALUES (2, 4, 'نافع', 'ونافع', 1, 2);
         INSERT INTO narrator_teacher (student_id, teacher_id, hadiths_count) VALUES (3, 1, 2);
         INSERT INTO narrator (id, name, is_narrator) VALUES (4, 'نافع', 1);
         INSERT INTO narrator_book (narrator_id, book_id) VALUES (1, 1), (4, 1);",
    )
    .unwrap();
    conn.execute(
        "INSERT INTO critic_say (id, narrator_id, text, sort) VALUES (1, 1, ?1, 1)",
        [t("ثقة")],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO judgment (id, scholar_id, text, link_id) VALUES (2, 1, ?1, 8)",
        [t("صحيح")],
    )
    .unwrap();
    conn.execute(
        "UPDATE compound_matn SET matn = ?1 WHERE id = 1",
        [t("متن")],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO expression_topic (id, text, parent_id, sibling_ord, node_id) VALUES (1, ?1, 0, 1, 5)",
        [t("النية")],
    )
    .unwrap();
    conn.execute("INSERT INTO proverb (id, text) VALUES (1, ?1)", [t("مثل")])
        .unwrap();
    let pair = talib_core::matn_comparison::Pair {
        slave: Some(10),
        note: None,
        sort: Some(1),
    };
    conn.execute(
        "INSERT INTO matn_comparison (master_id, pairs) VALUES (1, ?1)",
        [talib_core::matn_comparison::pack(&[pair])],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO hadith_number (kind, token, nodes) VALUES (1, '1', ?1)",
        [talib_core::packed::pack_ids(&[10]).unwrap()],
    )
    .unwrap();
    // narrators 1 and 4 named in hadith node 10 of book 1 (the index rows only: the fixture's text has no markup);
    // 1 is in its chain, 4 is not (named in the text only), 2 is in its chain and not named (chain only)
    for narrator in [1, 4] {
        conn.execute(
            "INSERT INTO markup_link (tag, in_list, link, nodes) VALUES ('راوي', 0, ?1, ?2)",
            rusqlite::params![narrator, talib_core::packed::pack_ids(&[10]).unwrap()],
        )
        .unwrap();
    }
    // 4's form «نافع», written «ونافع», in node 10's markup
    conn.execute(
        "INSERT INTO markup_link (tag, in_list, link, nodes) VALUES (?1, 0, 4, ?2)",
        rusqlite::params![
            talib_core::markup_index::name_form_tag("ونافع"),
            talib_core::packed::pack_ids(&[10]).unwrap()
        ],
    )
    .unwrap();
    db
}

/// The state over [`content_db`] (no index) and a user.db, in `dir`.
fn ready(dir: &Path) -> AppState {
    AppState::open(Config {
        content: ContentSource::Given {
            db: content_db(dir),
            index: None,
        },
        user_db: dir.join("user.db"),
    })
}

struct Fixture {
    state: AppState,
    _dir: TempDir,
}

fn fixture() -> Fixture {
    let dir = TempDir::new().unwrap();
    Fixture {
        state: ready(dir.path()),
        _dir: dir,
    }
}

async fn send(app: Router, req: Request<Body>) -> (StatusCode, http::HeaderMap, Vec<u8>) {
    let res = app.oneshot(req).await.unwrap();
    let (parts, body) = res.into_parts();
    (
        parts.status,
        parts.headers,
        body.collect().await.unwrap().to_bytes().to_vec(),
    )
}

async fn get(app: Router, uri: &str) -> (StatusCode, Value) {
    let (status, _, body) = send(app, Request::get(uri).body(Body::empty()).unwrap()).await;
    (status, serde_json::from_slice(&body).unwrap_or(Value::Null))
}

fn post_json(uri: &str, body: &Value) -> Request<Body> {
    post_text(uri, body.to_string())
}

/// A POST of JSON already written out.
fn post_text(uri: &str, json: String) -> Request<Body> {
    Request::post(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(json))
        .unwrap()
}

async fn post(app: Router, uri: &str, body: &Value) -> (StatusCode, Value) {
    let (status, _, body) = send(app, post_json(uri, body)).await;
    (status, serde_json::from_slice(&body).unwrap_or(Value::Null))
}

/// Waits (at most 10 s) until `done` holds of the state, woken by its changes.
async fn wait_until(state: &AppState, done: impl Fn(&AppState) -> bool) {
    let mut rx = state.watch();
    let waited = tokio::time::timeout(Duration::from_secs(10), async {
        while !done(state) {
            rx.changed().await.unwrap();
        }
    });
    waited.await.expect("the state did not get there in 10 s");
}

fn spec() -> Value {
    serde_json::to_value(talib_api::openapi()).unwrap()
}

// ---------- the route map ----------

/// A GET of every route that reads, on the fixture: its path in the description, a request to it, and the status it
/// answers (a missing record is a 404).
const GETS: &[(&str, &str, u16)] = &[
    ("/v1/nodes/{id}", "/v1/nodes/10", 200),
    (
        "/v1/books/{book}/nodes/{node}/children",
        "/v1/books/1/nodes/0/children",
        200,
    ),
    (
        "/v1/books/{book}/nodes/{node}/headings",
        "/v1/books/1/nodes/0/headings",
        200,
    ),
    ("/v1/hadith/{id}/services", "/v1/hadith/10/services", 200),
    (
        "/v1/hadith/{id}/service-texts",
        "/v1/hadith/10/service-texts?types=1,6",
        200,
    ),
    (
        "/v1/lexicons/{lexicon}/items/{item}/texts",
        "/v1/lexicons/1/items/71/texts",
        200,
    ),
    ("/v1/nodes/{id}/subjects", "/v1/nodes/10/subjects", 200),
    ("/v1/ayahs/{ayah}/tafsir", "/v1/ayahs/1192/tafsir", 200),
    ("/v1/ayahs/{ayah}/readings", "/v1/ayahs/1192/readings", 200),
    ("/v1/nodes/{id}/ancestors", "/v1/nodes/10/ancestors", 200),
    ("/v1/nodes/texts", "/v1/nodes/texts?ids=11,99,10", 200),
    ("/v1/nodes/cards", "/v1/nodes/cards?ids=11,99,10", 200),
    ("/v1/nodes/chapters", "/v1/nodes/chapters?ids=11,99,10", 200),
    ("/v1/books/{id}", "/v1/books/1", 200),
    ("/v1/books/{id}/summary", "/v1/books/1/summary", 200),
    ("/v1/books/{id}/editions", "/v1/books/1/editions", 200),
    ("/v1/book-categories", "/v1/book-categories?parent=0", 200),
    (
        "/v1/book-categories/{root}/books",
        "/v1/book-categories/1/books",
        200,
    ),
    (
        "/v1/books/narrator-counts",
        "/v1/books/narrator-counts",
        200,
    ),
    ("/v1/narrators/{id}", "/v1/narrators/1", 200),
    (
        "/v1/narrators/{id}/teachers",
        "/v1/narrators/1/teachers",
        200,
    ),
    (
        "/v1/narrators/{id}/students",
        "/v1/narrators/1/students",
        200,
    ),
    (
        "/v1/narrators/{id}/biography",
        "/v1/narrators/1/biography",
        200,
    ),
    (
        "/v1/narrators/{id}/biography/entries",
        "/v1/narrators/1/biography/entries",
        200,
    ),
    (
        "/v1/narrators/{id}/name-forms",
        "/v1/narrators/1/name-forms",
        200,
    ),
    (
        "/v1/narrators/{id}/name-forms/summed",
        "/v1/narrators/1/name-forms/summed",
        200,
    ),
    (
        "/v1/narrators/{id}/name-forms/{form}/hadiths",
        "/v1/narrators/4/name-forms/2/hadiths",
        200,
    ),
    ("/v1/narrators", "/v1/narrators", 200),
    ("/v1/narrators/totals", "/v1/narrators/totals", 200),
    (
        "/v1/narrators/in-books",
        "/v1/narrators/in-books?books=1",
        200,
    ),
    ("/v1/narrators/{id}/books", "/v1/narrators/1/books", 200),
    (
        "/v1/narrators/{id}/mentions",
        "/v1/narrators/4/mentions",
        200,
    ),
    (
        "/v1/narrators/{id}/teachers/{teacher}/hadiths",
        "/v1/narrators/1/teachers/2/hadiths",
        200,
    ),
    (
        "/v1/narrators/{id}/teachers/{teacher}/hadiths/forms",
        "/v1/narrators/1/teachers/2/hadiths/forms",
        200,
    ),
    (
        "/v1/narrators/{id}/books/{book}/hadiths",
        "/v1/narrators/1/books/1/hadiths",
        200,
    ),
    (
        "/v1/jarh-terms/{term}/narrators",
        "/v1/jarh-terms/1/narrators",
        200,
    ),
    ("/v1/critics", "/v1/critics", 200),
    ("/v1/narrators/{id}/sayings", "/v1/narrators/1/sayings", 200),
    (
        "/v1/narrators/{id}/sayings/by-critic",
        "/v1/narrators/1/sayings/by-critic",
        200,
    ),
    ("/v1/sayings", "/v1/sayings?ids=1,2", 200),
    ("/v1/isnads/{id}", "/v1/isnads/1", 404),
    ("/v1/hadith/{id}/isnads", "/v1/hadith/10/isnads", 200),
    (
        "/v1/hadith/{id}/chain-tree",
        "/v1/hadith/10/chain-tree?scope=takhreej",
        200,
    ),
    ("/v1/judgments/{id}", "/v1/judgments/1", 404),
    ("/v1/judgments", "/v1/judgments?ids=2,1,2", 200),
    ("/v1/judgments/scholars", "/v1/judgments/scholars", 200),
    (
        "/v1/books/{book}/pages/{page}/nodes",
        "/v1/books/1/pages/5/nodes?part=0",
        200,
    ),
    (
        "/v1/books/{book}/compare",
        "/v1/books/1/compare?with=2,3&show=additions",
        200,
    ),
    (
        "/v1/books/{book}/compare",
        "/v1/books/1/compare?with=2,3&show=agreed",
        200,
    ),
    (
        "/v1/books/{book}/compare",
        "/v1/books/1/compare?with=2&show=additions&texts_only=true",
        200,
    ),
    (
        "/v1/hadith/counterparts",
        "/v1/hadith/counterparts?ids=30,10,99&books=3,2",
        200,
    ),
    (
        "/v1/hadith/by-chain",
        "/v1/hadith/by-chain?narrators=2,1",
        200,
    ),
    ("/v1/narrators/names", "/v1/narrators/names?ids=1,99", 200),
    ("/v1/narrators/grades", "/v1/narrators/grades?ids=1,99", 200),
    ("/v1/critics/scholars", "/v1/critics/scholars", 200),
    (
        "/v1/critics/scholars/{scholar}/sayings",
        "/v1/critics/scholars/1/sayings",
        200,
    ),
    (
        "/v1/judgments/scholars/{scholar}/verdicts",
        "/v1/judgments/scholars/1/verdicts",
        200,
    ),
    ("/v1/hadith/{id}/judgments", "/v1/hadith/10/judgments", 200),
    (
        "/v1/hadith/{id}/judgments/by-scholar",
        "/v1/hadith/10/judgments/by-scholar",
        200,
    ),
    ("/v1/hadith/soundness", "/v1/hadith/soundness?ids=10,1", 200),
    ("/v1/hadith/{id}/takhreej", "/v1/hadith/10/takhreej", 200),
    (
        "/v1/hadith/{id}/takhreej-groups",
        "/v1/hadith/10/takhreej-groups",
        200,
    ),
    (
        "/v1/takhreej-groups/{group}/hadith",
        "/v1/takhreej-groups/3/hadith",
        200,
    ),
    (
        "/v1/hadith/{id}/takhreej-sharing",
        "/v1/hadith/10/takhreej-sharing",
        200,
    ),
    (
        "/v1/hadith/{id}/takhreej-books",
        "/v1/hadith/10/takhreej-books",
        200,
    ),
    ("/v1/hadith/{id}/additions", "/v1/hadith/10/additions", 200),
    ("/v1/hadith/{id}/witnesses", "/v1/hadith/12/witnesses", 200),
    (
        "/v1/hadith/{id}/commentaries",
        "/v1/hadith/10/commentaries",
        200,
    ),
    ("/v1/compound-matns/{id}", "/v1/compound-matns/1", 200),
    ("/v1/hadith/compound", "/v1/hadith/compound", 200),
    (
        "/v1/hadith/{id}/compound-matns",
        "/v1/hadith/10/compound-matns",
        200,
    ),
    (
        "/v1/matn-comparisons/{master}",
        "/v1/matn-comparisons/1",
        200,
    ),
    (
        "/v1/narrators/{id}/relations",
        "/v1/narrators/1/relations",
        200,
    ),
    (
        "/v1/narrators/{id}/relations/by-type",
        "/v1/narrators/1/relations/by-type",
        200,
    ),
    (
        "/v1/narrators/{id}/relations/pairs",
        "/v1/narrators/1/relations/pairs",
        200,
    ),
    (
        "/v1/narrators/{id}/relations/with/{other}",
        "/v1/narrators/1/relations/with/4",
        200,
    ),
    (
        "/v1/relation-types/{relation_type}/narrators",
        "/v1/relation-types/5/narrators",
        200,
    ),
    ("/v1/topics/scholars", "/v1/topics/scholars", 200),
    (
        "/v1/topics/scholars/{scholar}",
        "/v1/topics/scholars/7",
        200,
    ),
    (
        "/v1/topics/{topic}/sayings",
        "/v1/topics/5/sayings?scholar=7",
        200,
    ),
    ("/v1/topics/{topic}/hits", "/v1/topics/5/hits", 200),
    (
        "/v1/topics/{topic}/controversy-services",
        "/v1/topics/5/controversy-services",
        200,
    ),
    (
        "/v1/trees/{tree}/children",
        "/v1/trees/relation-types/children?parent=0",
        200,
    ),
    (
        "/v1/trees/{tree}/search",
        "/v1/trees/subject/search?q=%D8%A7%D9%84%D8%B4%D8%B9%D8%A8",
        200,
    ),
    ("/v1/indexes/{index}/items", "/v1/indexes/1/items", 200),
    ("/v1/index-kinds", "/v1/index-kinds", 200),
    ("/v1/subjects/{id}/hits", "/v1/subjects/1/hits", 200),
    ("/v1/subjects", "/v1/subjects", 200),
    ("/v1/subjects/{id}/count", "/v1/subjects/1/count", 200),
    ("/v1/proverbs", "/v1/proverbs", 200),
    ("/v1/jarh-terms", "/v1/jarh-terms", 200),
    (
        "/v1/hadith/numbered",
        "/v1/hadith/numbered?kind=1&token=1&book=1",
        200,
    ),
    (
        "/v1/attribute-nodes",
        "/v1/attribute-nodes?source=hadith&tag=%D8%B1%D8%A7%D9%88%D9%8A&value=1",
        200,
    ),
    ("/v1/views/{name}", "/v1/views/AmthalList?limit=5", 200),
    ("/v1/status", "/v1/status", 200),
    ("/v1/trail", "/v1/trail", 200),
    ("/v1/user/export", "/v1/user/export", 200),
    ("/v1/user/categories", "/v1/user/categories", 200),
    ("/v1/user/comments", "/v1/user/comments?node=10", 200),
    ("/v1/user/scopes", "/v1/user/scopes", 200),
];

/// The UI's sources (app/ui/src, its .ts and .vue files but the tests).
fn ui_sources() -> Vec<String> {
    let mut out = Vec::new();
    let mut dirs = vec![PathBuf::from(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../app/ui/src"
    ))];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            if path.is_dir() {
                dirs.push(path);
            } else if (name.ends_with(".ts") || name.ends_with(".vue"))
                && !name.ends_with(".spec.ts")
            {
                out.push(std::fs::read_to_string(&path).unwrap());
            }
        }
    }
    out
}

/// The routes the UI asks for: each `get("/v1/…"` and `post("/v1/…"` of its sources, with the method.
fn ui_routes() -> BTreeSet<(&'static str, String)> {
    let mut out = BTreeSet::new();
    for text in ui_sources() {
        for method in ["get", "post"] {
            let opening = format!("{method}(\"/v1/");
            for (at, _) in text.match_indices(&opening) {
                // a whole word: not `forget(` nor `.get(` of a Map
                let before = text[..at].chars().next_back();
                if before.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '.') {
                    continue;
                }
                let rest = &text[at + method.len() + 2..];
                let path = rest.split('"').next().unwrap_or_default();
                out.insert((method, path.to_owned()));
            }
        }
    }
    out
}

// every route the UI asks for is in the description, and so is every route of GETS
#[test]
fn every_ui_route_is_in_the_description() {
    let spec = spec();
    for (path, _, _) in GETS {
        assert!(
            spec["paths"][path]["get"].is_object(),
            "GET {path} is not in the description"
        );
    }
    let used = ui_routes();
    // the UI's own client (api.ts) and its screens: far more than a handful, or the scan found nothing
    assert!(used.len() > 50, "the UI's routes not found: {used:?}");
    for (method, path) in &used {
        assert!(
            spec["paths"][path.as_str()][*method].is_object(),
            "the UI asks for {method} {path}, not in the description"
        );
    }
}

// every route that reads answers on the small content.db; a missing record is a 404
#[tokio::test]
async fn every_reading_route_answers_on_the_fixture() {
    let f = fixture();
    let api = router(f.state.clone());
    for (_, uri, status) in GETS {
        let (got, body) = get(api.clone(), uri).await;
        assert_eq!(got.as_u16(), *status, "GET {uri}: {body}");
        if *status == 404 {
            assert_eq!(body["error"], "not_found", "{uri}");
        }
    }
}

// every route that reads gives the answer kept in tests/fixture-answers.json for the small content.db: each handler
// passes on what its read found, not an empty or made-up list (the real data's answers are e2e's routes-golden, run
// at the end; this runs with every change). Written again with TALIB_WRITE_ANSWERS=1 when an answer changes on purpose
#[tokio::test]
async fn every_reading_route_gives_its_kept_answer_on_the_fixture() {
    let f = fixture();
    let api = router(f.state.clone());
    let mut now = serde_json::Map::new();
    for (_, uri, _) in GETS {
        now.insert((*uri).to_owned(), get(api.clone(), uri).await.1);
    }
    let now = serde_json::to_string_pretty(&now).unwrap() + "\n";
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixture-answers.json");
    if std::env::var_os("TALIB_WRITE_ANSWERS").is_some() {
        std::fs::write(&path, &now).unwrap();
    }
    let kept: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_default())
        .unwrap_or_default();
    let now: Value = serde_json::from_str(&now).unwrap();
    for (_, uri, _) in GETS {
        assert_eq!(
            now[uri], kept[uri],
            "GET {uri}: not the kept answer; if it changed on purpose, write tests/fixture-answers.json again with \
             TALIB_WRITE_ANSWERS=1 cargo test -p talib-api --test api every_reading_route_gives_its_kept_answer"
        );
    }
}

// every route is under /v1/, documented, with a unique operation id and a tag
#[test]
fn every_route_is_under_v1_and_documented() {
    let spec = spec();
    let mut ids = Vec::new();
    let mut routes = 0;
    for (path, ops) in spec["paths"].as_object().unwrap() {
        assert!(path.starts_with("/v1/"), "{path}");
        for (method, op) in ops.as_object().unwrap() {
            routes += 1;
            let ok = ["200", "201", "202"]
                .iter()
                .any(|s| op["responses"][s].is_object());
            assert!(ok, "{method} {path} documents its answer");
            assert!(
                op["summary"].is_string() || op["description"].is_string(),
                "{method} {path} says what it does"
            );
            assert!(op["tags"][0].is_string(), "{method} {path} has a tag");
            ids.push(
                op["operationId"]
                    .as_str()
                    .unwrap_or_else(|| panic!("{method} {path} has no operationId")),
            );
            // only the writes to user.db, the settings, the setup and the two of the search are POSTs
            if method == "post" {
                let writes = path.starts_with("/v1/user/")
                    || [
                        "/v1/settings",
                        "/v1/setup/start",
                        "/v1/search",
                        "/v1/search/marks",
                    ]
                    .contains(&path.as_str());
                assert!(writes, "{path}");
            } else {
                assert_eq!(method, "get", "{path}");
            }
        }
    }
    let n = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), n, "operation ids are unique");
    assert_eq!(
        routes, 115,
        "88 reads of the content, status and setup, the trail, settings (get and post), 2 of the search, 16 of the user's data"
    );
}

// an answer's every property is required (null when missing); a request's defaulted
// fields may be left out
#[test]
fn every_answer_field_is_required_and_a_request_says_what_it_defaults() {
    let spec = spec();
    let schemas = spec["components"]["schemas"].as_object().unwrap();
    let requests: &[(&str, &[&str])] = &[
        (
            "SearchQuery",
            &[
                "misspell",
                "book_ids",
                "extra",
                "exclude",
                "subjects",
                "narrators",
                "topics",
                "offset",
                "limit",
            ],
        ),
        ("Criterion", &["misspell"]),
        ("SubjectCriterion", &["only"]),
        ("SettingsChange", &["loopback"]),
        ("LoopbackChange", &["enabled", "port"]),
        ("NewCategory", &["parent"]),
        ("MarksQuery", &["misspell", "book_ids", "extra"]),
        ("NewComment", &[]),
        ("CommentChange", &["category"]),
        ("CategoryMove", &["parent"]),
        ("NewScope", &[]),
        ("ScopeChange", &[]),
        ("Empty", &[]),
    ];
    fn check(name: &str, v: &Value, optional: &[&str]) {
        if let Some(props) = v.get("properties").and_then(Value::as_object) {
            let required: BTreeSet<&str> = v["required"]
                .as_array()
                .map(|r| r.iter().filter_map(Value::as_str).collect())
                .unwrap_or_default();
            for k in props.keys() {
                assert_eq!(
                    !required.contains(k.as_str()),
                    optional.contains(&k.as_str()),
                    "{name}.{k}: {v}"
                );
            }
        }
        for sub in ["allOf", "oneOf"] {
            for item in v[sub].as_array().into_iter().flatten() {
                check(name, item, optional);
            }
        }
    }
    for (name, schema) in schemas {
        let optional: &[&str] = requests.iter().find(|r| r.0 == name).map_or(&[], |r| r.1);
        check(name, schema, optional);
    }
    // an Option is nullable: the TS type is `T | null`; a grade's source too, sent as null when there is none
    assert!(
        schemas["Verdict"]["properties"]["from"]
            .to_string()
            .contains("null")
    );
    assert_eq!(
        schemas["BookSummary"]["properties"]["summary"]["type"],
        json!(["string", "null"])
    );
    assert!(
        schemas["Node"]["properties"]["hadith"]
            .to_string()
            .contains("null")
    );
    for (name, _) in requests {
        assert!(schemas.contains_key(*name), "{name} is a schema");
    }
}

// every `$ref` names a schema the description holds (a parameter's enum is inlined: utoipa does not collect it), so
// the UI's types generate from it
#[test]
fn every_ref_resolves() {
    fn walk(v: &Value, schemas: &serde_json::Map<String, Value>) {
        match v {
            Value::Object(o) => {
                if let Some(Value::String(r)) = o.get("$ref") {
                    let name = r.strip_prefix("#/components/schemas/").unwrap_or(r);
                    assert!(schemas.contains_key(name), "{r} is not in the description");
                }
                o.values().for_each(|x| walk(x, schemas));
            }
            Value::Array(a) => a.iter().for_each(|x| walk(x, schemas)),
            _ => {}
        }
    }
    let spec = spec();
    walk(&spec, spec["components"]["schemas"].as_object().unwrap());
}

// the committed openapi.json is the description the code makes (the UI's types are generated from it)
#[test]
fn the_committed_openapi_json_is_current() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("openapi.json");
    let now = serde_json::to_string_pretty(&talib_api::openapi()).unwrap() + "\n";
    if std::env::var_os("TALIB_WRITE_OPENAPI").is_some() {
        std::fs::write(&path, &now).unwrap();
    }
    let committed = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        committed == now,
        "crates/talib-api/openapi.json is stale; write it again with TALIB_WRITE_OPENAPI=1 cargo test -p talib-api --test api the_committed_openapi_json_is_current"
    );
}

// ---------- the answers ----------

// headings come as plain text: tarf, chapter_text and the search's heading, in the answers that hold them
#[tokio::test]
async fn headings_come_as_plain_text() {
    let f = fixture();
    let api = router(f.state.clone());
    let plain = "باب \"الإيمان\" & <غيره>";
    let (_, node) = get(api.clone(), "/v1/nodes/10").await;
    assert_eq!(node["tarf"], plain);
    assert_eq!(node["content"], "حدثنا");
    let (_, list) = get(api.clone(), "/v1/books/1/nodes/0/headings").await;
    assert_eq!(list[0]["tarf"], plain);
    let (_, list) = get(api.clone(), "/v1/nodes/10/ancestors").await;
    assert_eq!(list[0]["tarf"], plain);
    // the hadith first (10), then the other texts (11); the unknown id left out
    let (_, list) = get(api.clone(), "/v1/nodes/cards?ids=11,99,10").await;
    assert_eq!(
        (
            list[0]["id"].as_i64(),
            &list[0]["tarf"],
            list[1]["id"].as_i64()
        ),
        (Some(10), &json!(plain), Some(11))
    );
    let (_, list) = get(api.clone(), "/v1/nodes/texts?ids=10").await;
    assert_eq!(
        (&list[0]["tarf"], &list[0]["content"]),
        (&json!(plain), &json!("حدثنا"))
    );
}

// what talib-cli gives as tuples comes as named objects; a record that may be missing is a 404, its nullable text a
// field
#[tokio::test]
async fn tuples_are_named_objects() {
    let f = fixture();
    let api = router(f.state.clone());
    let app = || api.clone();
    assert_eq!(
        get(app(), "/v1/books/1/summary").await.1,
        json!({"summary": "ملخص"})
    );
    assert_eq!(
        get(app(), "/v1/books/9/summary").await.0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        get(app(), "/v1/books/1/editions").await.1,
        json!({"print1_edition": "ط1", "print2_edition": null})
    );
    assert_eq!(
        get(app(), "/v1/compound-matns/1").await.1,
        json!({"text": "متن"})
    );
    assert_eq!(
        get(app(), "/v1/compound-matns/2").await.0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        get(app(), "/v1/books/narrator-counts").await.1,
        json!([{"id": 1, "title": "كتاب", "narrators_count": 3}])
    );
    assert_eq!(
        get(app(), "/v1/books/1/nodes/0/children").await.1,
        json!([{"id": 10, "paragraph": 10}, {"id": 11, "paragraph": 11}])
    );
    // the hadith of a narrator in a book are the ones counted for it; none in a book he is not in
    assert_eq!(
        get(app(), "/v1/narrators/1/books").await.1,
        json!([{"book_id": 1, "title": "كتاب", "hadith_count": 1}])
    );
    // his hadiths are those of his chains: 2 is in the chain of hadith 10 and not named in its text (chain only), 4 is
    // named in its text and in no chain (text only: a mention, apart); the header's count is the chains' too
    assert_eq!(
        get(app(), "/v1/narrators/2/books").await.1,
        json!([{"book_id": 1, "title": "كتاب", "hadith_count": 1}])
    );
    assert_eq!(
        get(app(), "/v1/narrators/2/books/1/hadiths").await.1,
        json!([10])
    );
    assert_eq!(get(app(), "/v1/narrators/4/books").await.1, json!([]));
    assert_eq!(
        get(app(), "/v1/narrators/4/books/1/hadiths").await.1,
        json!([])
    );
    // named in the index of the texts, and the text does not say how: shown with the mentions
    assert_eq!(
        get(app(), "/v1/narrators/4/mentions").await.1,
        json!({"mentioned": [{"node_id": 10, "kind": "unclear"}], "others": []})
    );
    for in_the_chain in [1, 2] {
        assert_eq!(
            get(app(), &format!("/v1/narrators/{in_the_chain}/mentions"))
                .await
                .1,
            json!({"mentioned": [], "others": []})
        );
    }
    assert_eq!(
        get(app(), "/v1/narrators/1").await.1["hadiths_count"],
        json!(1)
    );
    assert_eq!(
        get(app(), "/v1/narrators/4").await.1["hadiths_count"],
        json!(0)
    );
    assert_eq!(
        get(app(), "/v1/narrators/x/mentions").await.0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        get(app(), "/v1/narrators/1/books/1/hadiths").await.1,
        json!([10])
    );
    assert_eq!(
        get(app(), "/v1/narrators/1/books/2/hadiths").await.1,
        json!([])
    );
    assert_eq!(
        get(app(), "/v1/narrators/1/books/x/hadiths").await.0,
        StatusCode::BAD_REQUEST
    );
    // a student's hadiths from a teacher are those of the chains where the teacher comes right before him, as many as
    // the link counts; none the other way, none from another narrator
    assert_eq!(
        get(app(), "/v1/narrators/1/teachers").await.1,
        json!([{"student_id": 1, "teacher_id": 2, "hadiths_count": 1}])
    );
    assert_eq!(
        get(app(), "/v1/narrators/1/teachers/2/hadiths").await.1,
        json!([10])
    );
    assert_eq!(
        get(app(), "/v1/narrators/2/teachers/1/hadiths").await.1,
        json!([])
    );
    assert_eq!(
        get(app(), "/v1/narrators/1/teachers/x/hadiths").await.0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        get(app(), "/v1/narrators/names?ids=1,99").await.1,
        json!([{"id": 1, "name": "أبو هريرة"}])
    );
    let grades = get(app(), "/v1/narrators/grades?ids=1").await.1;
    assert_eq!(grades[0]["id"], 1);
    // no words of Ibn Hajar: sent as null, as every other missing value
    assert_eq!(grades[0].get("rank_ibn_hajar"), Some(&Value::Null));
    assert_eq!(
        get(app(), "/v1/relation-types/5/narrators").await.1,
        json!([{"narrator_id": 1, "relations": 1}])
    );
    assert_eq!(
        get(app(), "/v1/topics/scholars").await.1,
        json!([{"scholar_id": 7, "sayings": 1}])
    );
    assert_eq!(
        get(app(), "/v1/jarh-terms").await.1,
        json!([{"id": 1, "text": "ثقة", "sort": 1, "is_taqrib": false}])
    );
    assert_eq!(
        get(app(), "/v1/jarh-terms/1/narrators").await.1,
        json!([{"narrator_id": 1, "say_id": null}])
    );
    let services = get(app(), "/v1/hadith/10/services").await.1;
    assert_eq!(
        services,
        json!([{"bit": 0, "code": "takhreej", "name": "التخريج"}, {"bit": 7, "code": "sharh", "name": "الشرح"}])
    );
    assert_eq!(
        get(app(), "/v1/nodes/10/subjects").await.1,
        json!([{"id": 2, "title": "الإيمان ‹ الشعب"}])
    );
    let view = get(app(), "/v1/views/AmthalList?limit=5").await.1;
    assert!(view["total"].is_u64() && view["rows"].is_array(), "{view}");
    assert_eq!(
        get(app(), "/v1/views/NoSuchView").await.1["error"],
        "not_found"
    );
}

// what is typed in a section of المعاجم والفهارس: the items of a tree with those above them, a page of them; the
// compound matns' hadiths by their words or their book's title, all of them for a blank
#[tokio::test]
async fn a_section_is_searched_by_what_is_typed() {
    let f = fixture();
    let api = router(f.state.clone());
    let (_, found) = get(api.clone(), "/v1/trees/subject/search?q=%D8%B4%D8%B9%D8%A8").await;
    assert_eq!(found["total"], 1);
    assert_eq!(found["hits"][0]["item"]["id"], 2);
    assert_eq!(
        found["hits"][0]["above"],
        json!([{"id": 1, "label": "الإيمان", "rawy_id": null}])
    );
    // «الايمان» without its hamza; past the last page nothing but the total
    let uri = "/v1/trees/subject/search?q=%D8%A7%D9%84%D8%A7%D9%8A%D9%85%D8%A7%D9%86&offset=1";
    let (_, past) = get(api.clone(), uri).await;
    assert_eq!((&past["total"], &past["hits"]), (&json!(1), &json!([])));
    for (typed, ids) in [
        ("", json!([10])),
        ("%20", json!([10])),
        ("%D8%AD%D8%AF%D8%AB", json!([10])),
        ("%D9%83%D8%AA%D8%A7%D8%A8", json!([10])),
        ("%D8%B2%D9%83%D8%A7%D8%A9", json!([])),
    ] {
        let (_, got) = get(api.clone(), &format!("/v1/hadith/compound?q={typed}")).await;
        assert_eq!(got, ids, "{typed}");
    }
}

// a value of the wrong type, a missing one or one not among the choices is a 400 with the one error body
#[tokio::test]
async fn a_malformed_request_is_a_400() {
    let f = fixture();
    let api = router(f.state.clone());
    let too_many = format!("/v1/hadith/soundness?ids={}", "1,".repeat(101));
    for uri in [
        "/v1/nodes/x",
        "/v1/books/1/nodes/y/children",
        "/v1/nodes/texts",
        "/v1/nodes/texts?ids=1,x",
        "/v1/hadith/10/chain-tree",
        "/v1/hadith/10/chain-tree?scope=all",
        "/v1/books/1/compare?with=2&show=both",
        "/v1/trees/nope/children",
        "/v1/trees/subject/search",
        "/v1/trees/subject/search?q=x&limit=0",
        "/v1/topics/5/sayings",
        "/v1/attribute-nodes?source=hadith&tag=x",
        "/v1/judgments/scholars/1/verdicts?limit=0",
        "/v1/judgments/scholars/1/verdicts?limit=1001",
        "/v1/judgments/scholars/1/verdicts?offset=-1",
        "/v1/hadith/soundness?ids=a",
        &too_many,
    ] {
        let (status, body) = get(api.clone(), uri).await;
        assert_eq!(
            (status, body["error"].as_str()),
            (StatusCode::BAD_REQUEST, Some("bad_request")),
            "{uri}: {body}"
        );
    }
}

// a scholar's verdicts come a page at a time with how many the filter finds, filtered as the window filters (a
// verdict typed with harakat finds its text without)
#[tokio::test]
async fn a_scholars_verdicts_come_a_page_at_a_time_filtered() {
    let f = fixture();
    let api = router(f.state.clone());
    let page = |uri: &'static str| {
        let api = api.clone();
        async move {
            let (status, body) = get(api, uri).await;
            assert_eq!(status, StatusCode::OK, "{uri}: {body}");
            let ids: Vec<i64> = body["verdicts"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v["judgment_id"].as_i64().unwrap())
                .collect();
            (body["total"].as_u64().unwrap(), ids)
        }
    };
    assert_eq!(
        page("/v1/judgments/scholars/1/verdicts").await,
        (1, vec![2])
    );
    assert_eq!(
        page("/v1/judgments/scholars/1/verdicts?offset=1").await,
        (1, vec![])
    );
    // صَحِيحٌ
    assert_eq!(
        page("/v1/judgments/scholars/1/verdicts?filter=%D8%B5%D9%8E%D8%AD%D9%90%D9%8A%D8%AD%D9%8C&limit=1").await,
        (1, vec![2])
    );
    // ضعيف, and a blank filter
    assert_eq!(
        page("/v1/judgments/scholars/1/verdicts?filter=%D8%B6%D8%B9%D9%8A%D9%81").await,
        (0, vec![])
    );
    assert_eq!(
        page("/v1/judgments/scholars/1/verdicts?filter=%20").await,
        (1, vec![2])
    );
    assert_eq!(page("/v1/judgments/scholars/9/verdicts").await, (0, vec![]));
}

// ---------- the skeleton ----------

// /docs is the Swagger page of every route, its assets served from the binary, with no network
#[tokio::test]
async fn the_docs_page_works_offline() {
    let f = fixture();
    let app = router(f.state.clone());
    let (status, headers, _) = send(
        app.clone(),
        Request::get(DOCS_PATH).body(Body::empty()).unwrap(),
    )
    .await;
    assert!(status.is_redirection(), "{status}");
    assert_eq!(headers[header::LOCATION], "/docs/");
    let (status, _, page) = send(
        app.clone(),
        Request::get("/docs/").body(Body::empty()).unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let page = String::from_utf8(page).unwrap();
    for asset in [
        "swagger-ui-bundle.js",
        "swagger-ui-standalone-preset.js",
        "swagger-ui.css",
        "swagger-initializer.js",
    ] {
        assert!(page.contains(asset), "{asset} is linked");
        let (status, _, body) = send(
            app.clone(),
            Request::get(format!("/docs/{asset}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{asset}");
        assert!(body.len() > 100, "{asset} is served from the binary");
    }
    assert!(
        !page.contains("http://") && !page.contains("https://"),
        "{page}"
    );
    let (_, _, init) = send(
        app.clone(),
        Request::get("/docs/swagger-initializer.js")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    let init = String::from_utf8(init).unwrap();
    assert!(init.contains(OPENAPI_PATH), "{init}");
    assert!(init.contains("\"validatorUrl\": \"none\""), "{init}");
    let (status, served) = get(app, OPENAPI_PATH).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(served, spec(), "the page's description is openapi()'s");
}

// every failure is a status and {error, message}, an unknown route and a wrong method too
#[tokio::test]
async fn unknown_routes_and_methods_answer_json_errors() {
    let f = fixture();
    let api = router(f.state.clone());
    for (method, uri, status, code) in [
        (
            Method::GET,
            "/v1/nowhere",
            StatusCode::NOT_FOUND,
            "not_found",
        ),
        (
            Method::GET,
            "/v1/nodes/",
            StatusCode::NOT_FOUND,
            "not_found",
        ),
        (Method::GET, "/v1", StatusCode::NOT_FOUND, "not_found"),
        (
            Method::PUT,
            "/v1/settings",
            StatusCode::METHOD_NOT_ALLOWED,
            "method_not_allowed",
        ),
        (
            Method::DELETE,
            "/v1/status",
            StatusCode::METHOD_NOT_ALLOWED,
            "method_not_allowed",
        ),
        (
            Method::POST,
            "/v1/nodes/10",
            StatusCode::METHOD_NOT_ALLOWED,
            "method_not_allowed",
        ),
    ] {
        let r = Request::builder()
            .method(method.clone())
            .uri(uri)
            .header(header::CONTENT_TYPE, "application/json");
        let (got, headers, body) = send(api.clone(), r.body(Body::from("{}")).unwrap()).await;
        assert_eq!(got, status, "{method} {uri}");
        assert_eq!(
            headers[header::CONTENT_TYPE],
            "application/json",
            "{method} {uri}"
        );
        let body: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
        assert_eq!(body["error"], code, "{method} {uri}: {body}");
        assert!(
            body["message"].as_str().unwrap().contains(uri),
            "{method} {uri}: {body}"
        );
    }
}

// the app's custom URI scheme: a request in, a response out, in memory; before the router, a JSON 503
#[tokio::test]
async fn dispatch_serves_the_custom_scheme() {
    let f = fixture();
    let req = http::Request::get("talib://localhost/v1/nodes/10")
        .body(Vec::new())
        .unwrap();
    let res = talib_api::dispatch(Some(router(f.state.clone())), req).await;
    assert_eq!(res.status(), StatusCode::OK);
    let body: Value = serde_json::from_slice(res.body()).unwrap();
    assert_eq!(body["id"], 10);
    let req = http::Request::get("talib://localhost/v1/status")
        .body(Vec::new())
        .unwrap();
    let res = talib_api::dispatch(None, req).await;
    assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(res.headers()[header::CONTENT_TYPE], "application/json");
    let body: Value = serde_json::from_slice(res.body()).unwrap();
    assert_eq!(body["error"], "starting", "{body}");
}

// ---------- the status and the first-start build ----------

/// Packed data of a content.db with one book and an empty index folder.
fn packed_data(dir: &Path) -> PathBuf {
    let src = dir.join("src");
    std::fs::create_dir_all(&src).unwrap();
    let db = src.join("content.db");
    let conn = Connection::open(&db).unwrap();
    talib_core::schema::Schema::load().create(&conn).unwrap();
    conn.execute_batch("INSERT INTO author (id, name) VALUES (1, 'a'); INSERT INTO book (id, title, author_id) VALUES (1, 'كتاب', 1);")
        .unwrap();
    drop(conn);
    let index = src.join("index");
    std::fs::create_dir_all(&index).unwrap();
    let packed = dir.join("packed");
    talib_core::data::pack(&db, &index, &packed, 3, 0).unwrap();
    packed
}

fn built_config(dir: &Path, packed: PathBuf) -> Config {
    Config {
        content: ContentSource::Built {
            packed,
            dir: dir.join("content"),
            free: Some(dir.join("free")),
        },
        user_db: dir.join("user.db"),
    }
}

// the version, and the build it is (scripts/build.sh's TALIB_BUILD, «rNNN.gHASH»): null when the
// build gave none, as `cargo test` does
#[tokio::test]
async fn the_status_says_the_version_and_the_build() {
    let f = fixture();
    let (_, st) = get(router(f.state.clone()), "/v1/status").await;
    assert_eq!(st["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(st["build"], json!(option_env!("TALIB_BUILD")));
    assert!(st.as_object().unwrap().contains_key("build"));
}

// the first start: nothing open, the setup needed; the build runs, then the content opens by itself; the next start
// opens it at once
#[tokio::test]
async fn the_first_start_builds_then_opens_the_content() {
    let dir = TempDir::new().unwrap();
    let config = built_config(dir.path(), packed_data(dir.path()));
    let state = AppState::open(config.clone());
    let (_, st) = get(router(state.clone()), "/v1/status").await;
    assert_eq!(
        (
            &st["content"],
            &st["user"],
            &st["setup"]["state"],
            &st["setup"]["needed"]
        ),
        (&json!(false), &json!(true), &json!("idle"), &json!(true))
    );
    let (status, body) = get(router(state.clone()), "/v1/books/1").await;
    assert_eq!(
        (status, body["error"].as_str()),
        (StatusCode::SERVICE_UNAVAILABLE, Some("no_content"))
    );
    let (status, st) = post(router(state.clone()), "/v1/setup/start", &json!({})).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{st}");
    // a second start joins the build
    assert_eq!(
        post(router(state.clone()), "/v1/setup/start", &json!({}))
            .await
            .0,
        StatusCode::ACCEPTED
    );
    wait_until(&state, |s| {
        s.setup().state != talib_api::SetupState::Building
    })
    .await;
    let (_, st) = get(router(state.clone()), "/v1/status").await;
    assert_eq!(
        (
            &st["setup"]["state"],
            &st["setup"]["needed"],
            &st["setup"]["step"]
        ),
        (&json!("done"), &json!(false), &json!("check")),
        "{st}"
    );
    assert_eq!(st["content"], true, "{st}");
    assert_eq!(
        get(router(state.clone()), "/v1/books/1").await.1["title"],
        "كتاب"
    );
    // the empty index folder of the packed data does not open: said, not pending forever
    wait_until(&state, |s| !get_blocking_pending(s)).await;
    let (_, st) = get(router(state), "/v1/status").await;
    assert!(
        st["search_error"].is_string() && st["search"] == false,
        "{st}"
    );
    // the next start opens the built data at once
    let next = AppState::open(config);
    let (_, st) = get(router(next.clone()), "/v1/status").await;
    assert_eq!(
        (&st["content"], &st["setup"]["needed"]),
        (&json!(true), &json!(false))
    );
    wait_until(&next, |s| !get_blocking_pending(s)).await;
}

fn get_blocking_pending(s: &AppState) -> bool {
    s.opened().search_pending
}

// built data damaged since: not opened, marked not built, so the setup is needed again
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn built_data_that_no_longer_opens_is_built_again() {
    let dir = TempDir::new().unwrap();
    let config = built_config(dir.path(), packed_data(dir.path()));
    let state = AppState::open(config.clone());
    state.start_setup().unwrap();
    wait_until(&state, |s| {
        s.setup().state != talib_api::SetupState::Building
    })
    .await;
    wait_until(&state, |s| !get_blocking_pending(s)).await;
    std::fs::write(dir.path().join("content/content.db"), b"damaged, same name").unwrap();
    let next = AppState::open(config);
    let (_, st) = get(router(next), "/v1/status").await;
    assert_eq!(
        (&st["content"], &st["setup"]["needed"]),
        (&json!(false), &json!(true)),
        "{st}"
    );
}

/// Writes `bytes` over the file at `at`, keeping its size.
fn overwrite(p: &Path, at: u64, bytes: &[u8]) {
    use std::io::{Seek, SeekFrom, Write};
    let mut f = std::fs::OpenOptions::new().write(true).open(p).unwrap();
    f.seek(SeekFrom::Start(at)).unwrap();
    f.write_all(bytes).unwrap();
}

/// A first start of `config`: built and opened, its index's opening over.
async fn built_and_opened(config: &Config) -> AppState {
    let state = AppState::open(config.clone());
    state.start_setup().unwrap();
    wait_until(&state, |s| {
        s.setup().state != talib_api::SetupState::Building
    })
    .await;
    assert_eq!(state.setup().state, talib_api::SetupState::Done);
    wait_until(&state, |s| !get_blocking_pending(s)).await;
    state
}

fn integrity_state(s: &AppState) -> Option<talib_api::IntegrityState> {
    s.integrity().map(|i| i.state)
}

/// The build of a rebuild is over (the setup is no longer building and the check no longer says rebuilding).
fn rebuilt(s: &AppState) -> bool {
    s.setup().state != talib_api::SetupState::Building
        && integrity_state(s) != Some(talib_api::IntegrityState::Rebuilding)
}

// the first build verifies what it built; the next start checks it again in the background: `ok`, with the upstream
// sha256 and the time of the check
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn built_data_is_checked_against_its_record_at_every_start() {
    let dir = TempDir::new().unwrap();
    let packed = packed_data(dir.path());
    let source = talib_core::data::read_manifest(&packed)
        .unwrap()
        .content
        .source_sha256;
    let config = built_config(dir.path(), packed);
    let first = built_and_opened(&config).await;
    let (_, st) = get(router(first.clone()), "/v1/status").await;
    assert_eq!(st["integrity"]["state"], "ok", "{st}");
    assert_eq!(st["integrity"]["source_sha256"], source.as_str());
    // a problem report's trail names the data by the same record: no sum computed again
    assert_eq!(
        get(router(first), "/v1/trail").await.1["integrity"],
        st["integrity"]
    );
    let at = st["integrity"]["checked_at"].as_str().unwrap().to_owned();
    let shape: String = at
        .chars()
        .map(|c| if c.is_ascii_digit() { '9' } else { c })
        .collect();
    assert_eq!(shape, "9999-99-99T99:99:99Z", "{at}");
    let next = AppState::open(config);
    // the content opens at once, the check runs meanwhile
    assert!(next.opened().content);
    wait_until(&next, |s| {
        integrity_state(s) == Some(talib_api::IntegrityState::Ok)
    })
    .await;
    let (_, st) = get(router(next), "/v1/status").await;
    assert_eq!(
        (&st["integrity"]["source_sha256"], &st["integrity"]["error"]),
        (&json!(source), &Value::Null),
        "{st}"
    );
    assert!(st["integrity"]["checked_at"].as_str().unwrap() >= at.as_str());
    // nothing to check for content given by the environment, nor before anything is built
    let given = AppState::open(Config {
        content: ContentSource::Given {
            db: dir.path().join("content/content.db"),
            index: None,
        },
        user_db: dir.path().join("user.db"),
    });
    assert_eq!(
        get(router(given), "/v1/status").await.1["integrity"],
        Value::Null
    );
    let empty = TempDir::new().unwrap();
    let fresh = AppState::open(built_config(empty.path(), packed_data(empty.path())));
    assert_eq!(
        get(router(fresh), "/v1/status").await.1["integrity"],
        Value::Null
    );
}

// a built content.db changed since its build where no read looks (its header's application id): the check at start
// finds it, and it is built again at once, without a restart
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn built_data_that_differs_from_its_record_is_built_again_at_once() {
    let dir = TempDir::new().unwrap();
    let config = built_config(dir.path(), packed_data(dir.path()));
    drop(built_and_opened(&config).await);
    let db = dir.path().join("content/content.db");
    let before = std::fs::read(&db).unwrap();
    overwrite(&db, 68, b"\x01\x02\x03\x04");
    let state = AppState::open(config);
    assert!(
        state.opened().content,
        "the damage is not where SQLite looks"
    );
    wait_until(&state, |s| {
        integrity_state(s) == Some(talib_api::IntegrityState::Rebuilding)
    })
    .await;
    let i = state.integrity().unwrap();
    assert!(i.error.unwrap().contains("content.db"));
    wait_until(&state, rebuilt).await;
    let (_, st) = get(router(state.clone()), "/v1/status").await;
    assert_eq!(
        (
            &st["integrity"]["state"],
            &st["setup"]["state"],
            &st["setup"]["needed"],
            &st["content"]
        ),
        (&json!("ok"), &json!("done"), &json!(false), &json!(true)),
        "{st}"
    );
    assert_eq!(std::fs::read(&db).unwrap(), before);
    assert_eq!(get(router(state), "/v1/books/1").await.1["title"], "كتاب");
}

/// Makes every new read of the built content.db fail as a damaged file: its header overwritten (SQLite reads it
/// again at the next read, as its change counter differs) - `SQLITE_NOTADB`.
fn damage_the_header(dir: &Path) {
    overwrite(&dir.join("content/content.db"), 0, &[0xFF; 100]);
}

// a read that SQLite says is of a damaged file: 503 `damaged`, the data closed and built again at once; damaged again
// in the same run, it is said (`unverifiable`), not built again
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_damaged_read_builds_the_data_again_once_a_run() {
    let dir = TempDir::new().unwrap();
    let config = built_config(dir.path(), packed_data(dir.path()));
    drop(built_and_opened(&config).await);
    let state = AppState::open(config);
    wait_until(&state, |s| {
        integrity_state(s) == Some(talib_api::IntegrityState::Ok)
    })
    .await;
    damage_the_header(dir.path());
    let (status, body) = get(router(state.clone()), "/v1/books/1").await;
    assert_eq!(
        (status, body["error"].as_str()),
        (StatusCode::SERVICE_UNAVAILABLE, Some("damaged")),
        "{body}"
    );
    wait_until(&state, rebuilt).await;
    let (_, st) = get(router(state.clone()), "/v1/status").await;
    assert_eq!(
        (
            &st["integrity"]["state"],
            &st["setup"]["state"],
            &st["content"]
        ),
        (&json!("ok"), &json!("done"), &json!(true)),
        "{st}"
    );
    assert_eq!(
        get(router(state.clone()), "/v1/books/1").await.1["title"],
        "كتاب"
    );
    // the loop guard: damaged again, said and left as it is
    damage_the_header(dir.path());
    let (status, body) = get(router(state.clone()), "/v1/books/1").await;
    assert_eq!(body["error"], "damaged", "{status} {body}");
    let (_, st) = get(router(state.clone()), "/v1/status").await;
    assert_eq!(
        (
            &st["integrity"]["state"],
            &st["setup"]["state"],
            &st["content"]
        ),
        (&json!("unverifiable"), &json!("done"), &json!(true)),
        "{st}"
    );
    assert!(talib_core::data::is_built(
        &dir.path().join("packed"),
        &dir.path().join("content")
    ));
}

// data whose rebuild still differs from the record: the build fails, said `unverifiable`, and is not run again
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_rebuild_that_still_differs_is_unverifiable_and_not_run_again() {
    let dir = TempDir::new().unwrap();
    let packed = packed_data(dir.path());
    let config = built_config(dir.path(), packed.clone());
    drop(built_and_opened(&config).await);
    // a record no build can meet, in the manifest and in built.json alike (so the data still counts as built)
    let mut m = talib_core::data::read_manifest(&packed).unwrap();
    m.built.as_mut().unwrap()[0].xxh3 = "0".repeat(32);
    let json = serde_json::to_vec_pretty(&m).unwrap();
    std::fs::write(packed.join(talib_core::data::MANIFEST), &json).unwrap();
    std::fs::write(
        dir.path().join("content").join(talib_core::data::BUILT),
        &json,
    )
    .unwrap();
    let state = AppState::open(config);
    wait_until(&state, |s| {
        integrity_state(s) == Some(talib_api::IntegrityState::Rebuilding)
    })
    .await;
    wait_until(&state, rebuilt).await;
    let (_, st) = get(router(state.clone()), "/v1/status").await;
    assert_eq!(
        (
            &st["integrity"]["state"],
            &st["setup"]["state"],
            &st["content"]
        ),
        (&json!("unverifiable"), &json!("error"), &json!(false)),
        "{st}"
    );
    assert!(
        st["setup"]["error"]
            .as_str()
            .unwrap()
            .contains("does not match"),
        "{st}"
    );
}

// content given by the environment is never built again: a damaged read is only said
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_damaged_read_of_given_content_is_only_said() {
    let dir = TempDir::new().unwrap();
    let config = built_config(dir.path(), packed_data(dir.path()));
    drop(built_and_opened(&config).await);
    let state = AppState::open(Config {
        content: ContentSource::Given {
            db: dir.path().join("content/content.db"),
            index: None,
        },
        user_db: dir.path().join("user.db"),
    });
    damage_the_header(dir.path());
    let (status, body) = get(router(state.clone()), "/v1/books/1").await;
    assert_eq!(
        (status, body["error"].as_str()),
        (StatusCode::SERVICE_UNAVAILABLE, Some("damaged"))
    );
    let (_, st) = get(router(state), "/v1/status").await;
    assert_eq!(
        (&st["integrity"], &st["setup"]["state"], &st["content"]),
        (&Value::Null, &json!("idle"), &json!(true)),
        "{st}"
    );
}

// built data whose build never wrote its built.json (killed after moving the files in) is not opened, though its
// content.db would open: the setup builds it again
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn built_data_without_its_built_json_is_not_opened() {
    let dir = TempDir::new().unwrap();
    let config = built_config(dir.path(), packed_data(dir.path()));
    let state = AppState::open(config.clone());
    state.start_setup().unwrap();
    wait_until(&state, |s| {
        s.setup().state != talib_api::SetupState::Building
    })
    .await;
    wait_until(&state, |s| !get_blocking_pending(s)).await;
    std::fs::remove_file(dir.path().join("content").join(talib_core::data::BUILT)).unwrap();
    let next = AppState::open(config);
    let (_, st) = get(router(next), "/v1/status").await;
    assert_eq!(
        (&st["content"], &st["setup"]["needed"]),
        (&json!(false), &json!(true)),
        "{st}"
    );
}

// the setup cannot start with no packed data, nor with the content given; a build that fails says why
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_setup_that_cannot_start_or_fails_says_why() {
    let dir = TempDir::new().unwrap();
    let state = AppState::open(built_config(dir.path(), dir.path().join("none")));
    let (status, body) = post(router(state.clone()), "/v1/setup/start", &json!({})).await;
    assert_eq!(
        (status, body["error"].as_str()),
        (StatusCode::INTERNAL_SERVER_ERROR, Some("setup"))
    );
    assert!(
        body["message"].as_str().unwrap().contains("missing"),
        "{body}"
    );
    let f = fixture();
    assert_eq!(
        post(router(f.state.clone()), "/v1/setup/start", &json!({}))
            .await
            .1["error"],
        "setup"
    );
    assert_eq!(
        get(router(f.state.clone()), "/v1/status").await.1["setup"]["needed"],
        false
    );
    // a manifest that is not one: the build starts, then fails
    let bad = dir.path().join("bad");
    std::fs::create_dir_all(&bad).unwrap();
    std::fs::write(bad.join("manifest.json"), b"not json").unwrap();
    let state = AppState::open(built_config(dir.path(), bad));
    assert_eq!(
        post(router(state.clone()), "/v1/setup/start", &json!({}))
            .await
            .0,
        StatusCode::ACCEPTED
    );
    wait_until(&state, |s| {
        s.setup().state != talib_api::SetupState::Building
    })
    .await;
    let (_, st) = get(router(state), "/v1/status").await;
    assert_eq!(
        (&st["setup"]["state"], &st["content"]),
        (&json!("error"), &json!(false))
    );
    assert!(st["setup"]["error"].is_string(), "{st}");
    // a body that is not {} is refused
    assert_eq!(
        post(router(f.state.clone()), "/v1/setup/start", &json!({"x": 1}))
            .await
            .0,
        StatusCode::BAD_REQUEST
    );
}

// no room on the disk: the build does not begin, the setup says how much it needs and how much there is, in numbers;
// asked again with the room there, it builds, and the numbers are gone
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_disk_without_the_room_is_said_before_the_build() {
    let dir = TempDir::new().unwrap();
    let packed = packed_data(dir.path());
    let need = talib_core::data::room(&talib_core::data::read_manifest(&packed).unwrap()).unwrap();
    let state = AppState::open(built_config(dir.path(), packed));
    let over = |s: &AppState| s.setup().state != talib_api::SetupState::Building;
    std::fs::write(dir.path().join("free"), format!("{}\n", need - 1)).unwrap();
    state.start_setup().unwrap();
    wait_until(&state, over).await;
    let (_, st) = get(router(state.clone()), "/v1/status").await;
    assert_eq!(
        (&st["setup"]["state"], &st["setup"]["room"]),
        (&json!("error"), &json!({"needed": need, "free": need - 1})),
        "{st}"
    );
    assert_eq!(st["setup"]["step"], Value::Null);
    assert!(st["setup"]["error"].as_str().unwrap().contains("free"));
    // nothing was written
    assert!(!dir.path().join("content").exists());
    std::fs::write(dir.path().join("free"), need.to_string()).unwrap();
    state.start_setup().unwrap();
    wait_until(&state, over).await;
    let (_, st) = get(router(state.clone()), "/v1/status").await;
    assert_eq!(
        (&st["setup"]["state"], &st["setup"]["room"], &st["content"]),
        (&json!("done"), &Value::Null, &json!(true)),
        "{st}"
    );
    wait_until(&state, |s| !get_blocking_pending(s)).await;
}

// a content.db that is missing or not SQLite opens nothing, and says no_content
#[tokio::test]
async fn a_content_db_that_cannot_open_leaves_no_content() {
    let dir = TempDir::new().unwrap();
    let bad = dir.path().join("bad.db");
    std::fs::write(&bad, b"not sqlite at all").unwrap();
    for db in [dir.path().join("none.db"), bad] {
        let state = AppState::open(Config {
            content: ContentSource::Given { db, index: None },
            user_db: dir.path().join("u.db"),
        });
        let (status, body) = get(router(state), "/v1/books/1").await;
        assert_eq!(
            (status, body["error"].as_str()),
            (StatusCode::SERVICE_UNAVAILABLE, Some("no_content"))
        );
    }
}

/// Five hadith paragraphs, nodes 10..14, over the toy index (rows 0..4); node 14 is not a leaf.
fn content_with_index(dir: &Path) -> (PathBuf, PathBuf) {
    let db = dir.join("search.db");
    let conn = Connection::open(&db).unwrap();
    talib_core::schema::Schema::load().create(&conn).unwrap();
    conn.execute_batch("INSERT INTO author (id, name) VALUES (1, 'a'); INSERT INTO book (id, title, author_id) VALUES (1, 'كتاب', 1);")
        .unwrap();
    for i in 0..5_i64 {
        conn.execute(
            "INSERT INTO node (id, book_id, parent_id, sibling_ord, is_leaf, is_paragraph, tarf, part_num, page_num)
             VALUES (?1, 1, 0, ?2, ?3, 1, ?4, 1, ?5)",
            rusqlite::params![10 + i, i, i64::from(i != 4), Vec::<u8>::new(), 100 + i],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO hadith (node_id, numbering_print1) VALUES (?1, ?2)",
            rusqlite::params![10 + i, i.to_string()],
        )
        .unwrap();
    }
    // topic 1 holds node 10 and, under it, topic 2 nodes 12 and 14 (not a leaf) and 99 (not a hadith)
    conn.execute_batch(
        "INSERT INTO subject (id, title, parent_id) VALUES (1, 'أ', 0), (2, 'ب', 1);
         INSERT INTO subject_hit (subject_id, node_id) VALUES (1, 10), (2, 12), (2, 14), (2, 99);",
    )
    .unwrap();
    // narrator 7 in the chains of 11 and 12 (twice in 12's), 8 in those of 12 and 14 (not a leaf)
    conn.execute_batch(
        "INSERT INTO isnad_narrator (isnad_id, pos, narrator_id) VALUES (1, 1, 7), (2, 1, 7), (2, 2, 8), (3, 1, 7), (4, 1, 8);
         INSERT INTO hadith_isnad (hadith_id, isnad_id, isnad_kind, tahdith_chain_id) VALUES
           (11, 1, 1, 0), (12, 2, 1, 0), (12, 3, 1, 0), (14, 4, 1, 0);",
    )
    .unwrap();
    drop(conn);
    let index = dir.join("index");
    talib_core::search::tantivy_index::build(&index, &talib_core::search::testdata::toy(), 5)
        .unwrap();
    (db, index)
}

fn search_body(text: &str, more: Value) -> Value {
    let mut b = json!({"mode": "root", "combine": "any", "text": text});
    if let (Some(b), Some(m)) = (b.as_object_mut(), more.as_object()) {
        b.extend(m.clone());
    }
    b
}

// a tag that markup_link does not index is found by reading the texts: each node by its source (a hadith or another
// text), the attribute compared whole; a text without markup is passed over
#[tokio::test]
async fn an_unindexed_attribute_is_found_by_reading_the_texts_of_its_source() {
    let dir = TempDir::new().unwrap();
    let db = content_db(dir.path());
    let conn = Connection::open(&db).unwrap();
    let raw: Vec<u8> = conn
        .query_row(
            "SELECT bytes FROM _dict WHERE tbl = 'node' AND col = 'content'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let mut codec = TextCodec::new(&Dictionary::from_bytes(raw)).unwrap();
    let marked = codec.encode("<مثال ربط=\"7\">أ</مثال> حدثنا").unwrap();
    conn.execute(
        "INSERT INTO node (id, book_id, parent_id, sibling_ord, is_leaf, is_paragraph, content) VALUES
           (12, 1, 0, 3, 1, 1, ?1), (13, 1, 0, 4, 1, 1, ?1)",
        [&marked],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO hadith (node_id, numbering_print1) VALUES (12, '2')",
        [],
    )
    .unwrap();
    drop(conn);
    let state = AppState::open(Config {
        content: ContentSource::Given { db, index: None },
        user_db: dir.path().join("u.db"),
    });
    let api = router(state);
    let tag = "%D9%85%D8%AB%D8%A7%D9%84";
    for (source, value, want) in [
        ("hadith", "7", json!([12])),
        ("services", "7", json!([13])),
        ("hadith", "07", json!([])),
    ] {
        let uri = format!("/v1/attribute-nodes?source={source}&tag={tag}&value={value}");
        assert_eq!(
            get(api.clone(), &uri).await,
            (StatusCode::OK, want),
            "{uri}"
        );
    }
}

// a problem report's trail: the content calls, the oldest first, a search with its body (a replay needs it), the query
// of a GET kept; nothing of the user's routes (user.db, the settings), nor the status nor the trail itself
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_trail_keeps_the_content_calls_and_no_user_route() {
    let dir = TempDir::new().unwrap();
    let (db, index) = content_with_index(dir.path());
    let state = AppState::open(Config {
        content: ContentSource::Given {
            db,
            index: Some(index),
        },
        user_db: dir.path().join("u.db"),
    });
    let api = router(state.clone());
    wait_until(&state, |s| !get_blocking_pending(s)).await;
    assert_eq!(get(api.clone(), "/v1/books/1").await.0, StatusCode::OK);
    post(api.clone(), "/v1/user/categories", &json!({"name": "خاص"})).await;
    get(api.clone(), "/v1/user/categories").await;
    get(api.clone(), "/v1/user/scopes").await;
    get(api.clone(), "/v1/user/export").await;
    get(api.clone(), "/v1/status").await;
    get(api.clone(), "/v1/settings").await;
    let body = search_body("كتب", json!({"limit": 5}));
    assert_eq!(
        post(api.clone(), "/v1/search", &body).await.0,
        StatusCode::OK
    );
    get(api.clone(), "/v1/nodes/10?unused=1").await;
    let (status, t) = get(api.clone(), "/v1/trail").await;
    assert_eq!(status, StatusCode::OK, "{t}");
    assert_eq!(t["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(t["build"], json!(option_env!("TALIB_BUILD")));
    // content given by the environment has no record to name it by
    assert!(t["integrity"].is_null());
    assert_eq!(
        t["calls"],
        json!([
            {"method": "GET", "path": "/v1/books/1", "body": null},
            {"method": "POST", "path": "/v1/search", "body": body.to_string()},
            {"method": "GET", "path": "/v1/nodes/10?unused=1", "body": null},
        ])
    );
    let (_, again) = get(api, "/v1/trail").await;
    assert_eq!(again["calls"], t["calls"]);
}

// the trail holds the last 100 calls, the oldest dropped first
#[tokio::test]
async fn the_trail_keeps_the_last_100_calls() {
    let f = fixture();
    let api = router(f.state.clone());
    for i in 0..105 {
        get(api.clone(), &format!("/v1/books/1?n={i}")).await;
    }
    let (_, t) = get(api, "/v1/trail").await;
    let calls = t["calls"].as_array().unwrap();
    assert_eq!(calls.len(), 100);
    assert_eq!(calls[0]["path"], "/v1/books/1?n=5");
    assert_eq!(calls[99]["path"], "/v1/books/1?n=104");
}

// an answer of data not ready (503: the index still opening, no content, being built) is not kept: a replay on the
// data ready would answer otherwise
#[tokio::test]
async fn the_trail_leaves_out_the_answers_of_data_not_ready() {
    let f = fixture();
    let api = router(f.state.clone());
    let (status, _) = post(api.clone(), "/v1/search", &search_body("كتب", json!({}))).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(get(api, "/v1/trail").await.1["calls"], json!([]));
    let dir = TempDir::new().unwrap();
    let none = router(AppState::open(Config {
        content: ContentSource::Given {
            db: dir.path().join("none.db"),
            index: None,
        },
        user_db: dir.path().join("u.db"),
    }));
    assert_eq!(
        get(none.clone(), "/v1/books/1").await.0,
        StatusCode::SERVICE_UNAVAILABLE
    );
    assert_eq!(get(none, "/v1/trail").await.1["calls"], json!([]));
}

// the index opens in the background, the content answers at once; then the search pages and combines criteria
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_index_opens_in_the_background_and_then_searches() {
    let dir = TempDir::new().unwrap();
    let (db, index) = content_with_index(dir.path());
    let state = AppState::open(Config {
        content: ContentSource::Given {
            db,
            index: Some(index),
        },
        user_db: dir.path().join("u.db"),
    });
    let api = router(state.clone());
    assert_eq!(get(api.clone(), "/v1/books/1").await.1["title"], "كتاب");
    wait_until(&state, |s| !get_blocking_pending(s)).await;
    let (_, st) = get(api.clone(), "/v1/status").await;
    assert!(st["search"] == true && st["search_error"].is_null(), "{st}");
    let ids = |v: &Value| {
        v["hits"]
            .as_array()
            .unwrap()
            .iter()
            .map(|h| h["node_id"].as_i64().unwrap())
            .collect::<Vec<_>>()
    };
    let (status, all) = post(api.clone(), "/v1/search", &search_body("كتب", json!({}))).await;
    assert_eq!(status, StatusCode::OK, "{all}");
    assert_eq!(
        (all["total"].as_u64(), ids(&all)),
        (Some(4), vec![10, 11, 12, 13])
    );
    assert_eq!(all["books"], 1, "the books of the index");
    assert_eq!(
        all["hits"][0],
        json!({"node_id": 10, "book_id": 1, "book_title": "كتاب", "heading": "", "numbering_print1": "0", "part_num": 1, "page_num": 100})
    );
    let (_, page) = post(
        api.clone(),
        "/v1/search",
        &search_body("كتب", json!({"offset": 2, "limit": 1})),
    )
    .await;
    assert_eq!((page["total"].as_u64(), ids(&page)), (Some(4), vec![12]));
    let extra = json!({"extra": [{"mode": "exact", "combine": "any", "text": "البيت"}]});
    let (_, both) = post(api.clone(), "/v1/search", &search_body("كتب", extra)).await;
    assert_eq!((both["total"].as_u64(), ids(&both)), (Some(1), vec![11]));
    // the limit is 1 to 1000 (it was clamped to 1000 before); an unknown field or mode is refused
    for more in [
        json!({"limit": 0}),
        json!({"limit": 1001}),
        json!({"page": 1}),
        json!({"mode": "nope"}),
    ] {
        let (status, body) =
            post(api.clone(), "/v1/search", &search_body("كتب", more.clone())).await;
        assert_eq!(
            (status, body["error"].as_str()),
            (StatusCode::BAD_REQUEST, Some("bad_request")),
            "{more}"
        );
    }
    assert_eq!(
        post(
            api,
            "/v1/search",
            &search_body("كتب", json!({"limit": 1000}))
        )
        .await
        .0,
        StatusCode::OK
    );
}

/// The state over [`content_with_index`], its index open.
async fn searching(dir: &Path) -> AppState {
    let (db, index) = content_with_index(dir);
    let state = AppState::open(Config {
        content: ContentSource::Given {
            db,
            index: Some(index),
        },
        user_db: dir.join("u.db"),
    });
    wait_until(&state, |s| !get_blocking_pending(s)).await;
    state
}

// asked for, the topic the words name comes with the hits, counted in the books searched; near ones when they are nowhere
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_search_offers_the_topics_its_words_name() {
    let dir = TempDir::new().unwrap();
    let (db, index) = content_with_index(dir.path());
    let conn = rusqlite::Connection::open(&db).unwrap();
    // each has ten texts, of which the index has three and one
    conn.execute_batch(
        "INSERT INTO subject (id, title, parent_id) VALUES (3, 'الكتب', 2), (4, 'خزانة الدار', 1);
         WITH RECURSIVE n(i) AS (SELECT 100 UNION ALL SELECT i + 1 FROM n WHERE i < 108)
         INSERT INTO subject_hit (subject_id, node_id) SELECT 3, i FROM n UNION ALL SELECT 4, i FROM n;
         INSERT INTO subject_hit (subject_id, node_id) VALUES (3, 10), (3, 11), (3, 12), (4, 13);",
    )
    .unwrap();
    drop(conn);
    let state = AppState::open(Config {
        content: ContentSource::Given {
            db,
            index: Some(index),
        },
        user_db: dir.path().join("u.db"),
    });
    wait_until(&state, |s| !get_blocking_pending(s)).await;
    let api = router(state);
    let ask = async |text: &str, more: Value| {
        let (status, page) = post(api.clone(), "/v1/search", &search_body(text, more)).await;
        assert_eq!(status, StatusCode::OK, "{page}");
        page
    };
    let books = json!({"id": 3, "title": "الكتب", "path": ["ب"], "count": 3, "near": false});
    let page = ask("كتب", json!({"topics": true})).await;
    assert_eq!(page["topics"], json!([books]));
    // on every page of the search
    let page = ask("كتب", json!({"topics": true, "offset": 2})).await;
    assert_eq!(page["topics"], json!([books]));
    // not asked for, in books that have none of its texts, or with words that are not all of the search: not said
    for more in [
        json!({}),
        json!({"topics": true, "book_ids": [9]}),
        json!({"topics": true, "narrators": [7]}),
        json!({"topics": true, "subjects": [{"id": 3}]}),
        json!({"topics": true, "extra": [{"mode": "exact", "combine": "any", "text": "البيت"}]}),
        json!({"topics": true, "exclude": [{"mode": "exact", "combine": "any", "text": "البيت"}]}),
    ] {
        assert!(ask("كتب", more.clone()).await["topics"].is_null(), "{more}");
    }
    // a phrase in no text has the topics near it; one word none, nor another search than the nearest
    let near = json!([
        {"id": 3, "title": "الكتب", "path": ["ب"], "count": 3, "near": true},
        {"id": 4, "title": "خزانة الدار", "path": [], "count": 1, "near": true},
    ]);
    let nearest = json!({"topics": true, "mode": "exact", "combine": "nearest"});
    assert_eq!(ask("خزانة كتب", nearest.clone()).await["topics"], near);
    assert!(ask("خزانة", nearest).await["topics"].is_null());
    let all = json!({"topics": true, "mode": "exact", "combine": "phrase"});
    assert!(ask("خزانة كتب", all).await["topics"].is_null());
}

/// The total and the node ids of a search's page.
async fn found(api: Router, body: &Value) -> (u64, Vec<i64>) {
    let (status, page) = post(api, "/v1/search", body).await;
    assert_eq!(status, StatusCode::OK, "{body}: {page}");
    let ids = page["hits"]
        .as_array()
        .unwrap()
        .iter()
        .map(|h| h["node_id"].as_i64().unwrap())
        .collect();
    (page["total"].as_u64().unwrap(), ids)
}

// the nearest search: the texts with the phrase, then with all the words, then with some, each tier counted; the pages go
// through them, and the other criteria narrow them in their order
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_nearest_texts_come_first_and_each_tier_is_counted() {
    let dir = TempDir::new().unwrap();
    let api = router(searching(dir.path()).await);
    let near = |mode: &str, text: &str, more: Value| {
        let mut body = search_body(text, json!({"mode": mode, "combine": "nearest"}));
        body.as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        body
    };
    // rows: 10 "كتب في"; 11 "كاتب في البيت"; 12 "في كتاب"; 13 "كتاب" (كتاب is rarer than في)
    let all = [12, 13, 10, 11];
    let in_the_book = json!([{"mode": "exact", "combine": "nearest", "text": "البيت في"}]);
    for (body, tiers, want) in [
        (near("exact", "في كتاب", json!({})), [1, 0, 3], &all[..]),
        (
            near("exact", "في كتاب", json!({"offset": 1, "limit": 2})),
            [1, 0, 3],
            &all[1..3],
        ),
        (
            near("exact", "في كتاب", json!({"offset": 3, "limit": 2})),
            [1, 0, 3],
            &all[3..],
        ),
        (
            near("root", "كتب في", json!({})),
            [2, 1, 1],
            &[10, 11, 12, 13],
        ),
        (near("root", "كتب", json!({})), [4, 0, 0], &[10, 11, 12, 13]),
        (
            near("exact", "في كتاب", json!({"narrators": [7]})),
            [1, 0, 1],
            &[12, 11],
        ),
        (
            near("exact", "في كتاب", json!({"subjects": [{"id": 1}]})),
            [1, 0, 1],
            &[12, 10],
        ),
        // as one more criterion it means all the words
        (
            near("exact", "في كتاب", json!({"extra": in_the_book.clone()})),
            [0, 0, 1],
            &[11],
        ),
    ] {
        let (status, page) = post(api.clone(), "/v1/search", &body).await;
        assert_eq!(status, StatusCode::OK, "{body}: {page}");
        let counts = ["phrase", "all", "some"].iter().zip(tiers);
        let tiers: Vec<Value> = counts
            .map(|(t, n)| json!({"tier": t, "count": n}))
            .collect();
        assert_eq!(page["tiers"], json!(tiers), "{body}");
        let got = found(api.clone(), &body).await;
        let total: u64 = tiers.iter().filter_map(|t| t["count"].as_u64()).sum();
        assert_eq!(got, (total, want.to_vec()), "{body}");
    }
    // without words of its own the search has no tiers, nor has another combination
    for body in [
        near("exact", "", json!({"extra": in_the_book})),
        search_body("البيت", json!({"mode": "exact"})),
    ] {
        let (_, page) = post(api.clone(), "/v1/search", &body).await;
        assert!(page.get("tiers").is_none(), "{page}");
        assert_eq!(found(api.clone(), &body).await, (1, vec![11]));
    }
}

/// The index of [`content_with_index`] with the texts of its hadiths, and a service book of two passages (34).
async fn searching_texts(dir: &Path) -> AppState {
    let (db, index) = content_with_index(dir);
    let conn = Connection::open(&db).unwrap();
    let raw = "قال الشارح في الكتاب ".repeat(8).into_bytes();
    let mut codec = TextCodec::new(&Dictionary::from_bytes(raw.clone())).unwrap();
    conn.execute(
        "INSERT INTO _dict (tbl, col, version, sha256, bytes) VALUES ('node', 'content', 1, '', ?1)",
        [&raw],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO book (id, title, kind) VALUES (34, 'الشرح', 1)",
        [],
    )
    .unwrap();
    for (id, text) in [
        (10, "كَتب في"),
        (11, "<متن>كاتب في البيت</متن>"),
        (12, "في -كتاب"),
        (13, "كتاب"),
    ] {
        conn.execute(
            "UPDATE node SET content = ?2 WHERE id = ?1",
            rusqlite::params![id, codec.encode(text).unwrap()],
        )
        .unwrap();
    }
    for (id, text) in [
        (60, "<مسألة>قال الشارح: كتاب</مسألة>"),
        (61, "في البيت كاتب"),
    ] {
        conn.execute(
            "INSERT INTO node (id, book_id, parent_id, sibling_ord, is_leaf, is_paragraph, content, part_num, page_num)
             VALUES (?1, 34, 0, ?1, 1, 1, ?2, 3, ?1)",
            rusqlite::params![id, codec.encode(text).unwrap()],
        )
        .unwrap();
    }
    drop(conn);
    let state = AppState::open(Config {
        content: ContentSource::Given {
            db,
            index: Some(index),
        },
        user_db: dir.join("u.db"),
    });
    wait_until(&state, |s| !get_blocking_pending(s)).await;
    state
}

// a service book (the index holds the hadith books only) is searched in its own texts when it is asked for, with the
// engine's modes, its hits as a hadith book's; a search of all the books is a search of the hadith books, as before
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_service_book_asked_for_is_searched_in_its_texts() {
    let dir = TempDir::new().unwrap();
    let api = router(searching_texts(dir.path()).await);
    let books = |ids: Value| json!({"book_ids": ids});
    assert_eq!(
        found(api.clone(), &search_body("كتب", books(json!([34])))).await,
        (2, vec![60, 61])
    );
    let exact = json!({"mode": "exact", "combine": "any", "text": "الشارح", "book_ids": [34]});
    assert_eq!(found(api.clone(), &exact).await, (1, vec![60]));
    let (_, page) = post(api.clone(), "/v1/search", &exact).await;
    assert_eq!(
        page["hits"][0],
        json!({"node_id": 60, "book_id": 34, "book_title": "الشرح", "heading": null, "numbering_print1": null, "part_num": 3, "page_num": 60})
    );
    assert_eq!(
        found(api.clone(), &search_body("كتب", books(json!([34, 1]))))
            .await
            .0,
        6
    );
    assert_eq!(
        found(api, &search_body("كتب", json!({}))).await,
        (4, vec![10, 11, 12, 13])
    );
}

// the words matched are said by their places in the stored text, in the mode of the search and no other word: a book of
// service has its own; a text that is not there is left out
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_words_a_search_matched_are_marked_in_its_texts() {
    let dir = TempDir::new().unwrap();
    let api = router(searching_texts(dir.path()).await);
    let ask = |mode: &str, combine: &str, text: &str, nodes: Value| json!({"mode": mode, "combine": combine, "text": text, "nodes": nodes});
    let mark =
        |start: usize, end: usize, word: usize| json!({"start": start, "end": end, "word": word});
    let mut with_more = ask("exact", "any", "في", json!([11]));
    with_more["extra"] = json!([{"mode": "exact", "combine": "any", "text": "البيت"}]);
    let mut service = ask("exact", "any", "الشارح", json!([60, 61]));
    service["book_ids"] = json!([34]);
    for (body, want) in [
        (
            ask("exact", "any", "كتب", json!([10, 11, 999])),
            json!([{"node_id": 10, "marks": [mark(0, 4, 0)]}, {"node_id": 11, "marks": []}]),
        ),
        (
            ask("root", "any", "كتب", json!([13, 11])),
            json!([{"node_id": 13, "marks": [mark(0, 4, 0)]}, {"node_id": 11, "marks": [mark(5, 9, 0)]}]),
        ),
        (
            ask("exact", "phrase", "في كتاب", json!([12])),
            json!([{"node_id": 12, "marks": [mark(0, 2, 0), mark(4, 8, 1)]}]),
        ),
        (
            with_more,
            json!([{"node_id": 11, "marks": [mark(10, 12, 0), mark(13, 18, 1)]}]),
        ),
        (
            service,
            json!([{"node_id": 60, "marks": [mark(11, 17, 0)]}, {"node_id": 61, "marks": []}]),
        ),
    ] {
        let (status, got) = post(api.clone(), "/v1/search/marks", &body).await;
        assert_eq!((status, &got), (StatusCode::OK, &want), "{body}");
    }
    let mut empty = ask("exact", "any", "في", json!([11]));
    empty["extra"] = json!([{"mode": "exact", "combine": "any", "text": " "}]);
    for bad in [
        ask("exact", "any", " ", json!([10])),
        ask("exact", "any", "في", json!([])),
        empty,
    ] {
        let (status, _) = post(api.clone(), "/v1/search/marks", &bad).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{bad}");
    }
}

// words that no hit has: those with them are taken from the hits of the words, the topics and the narrators, in the mode
// and the combination they are given; alone they are no search
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_hits_with_the_words_excluded_are_left_out() {
    let dir = TempDir::new().unwrap();
    let api = router(searching(dir.path()).await);
    let out =
        |combine: &str, text: &str| json!([{"mode": "exact", "combine": combine, "text": text}]);
    let ids = |v: &Value| -> Vec<i64> {
        let hits = v["hits"].as_array().unwrap();
        hits.iter()
            .map(|h| h["node_id"].as_i64().unwrap())
            .collect()
    };
    for (text, more, want) in [
        (
            "كتب",
            json!({"exclude": out("any", "البيت")}),
            vec![10, 12, 13],
        ),
        (
            "كتب",
            json!({"exclude": out("phrase", "في كتاب")}),
            vec![10, 11, 13],
        ),
        (
            "كتب",
            json!({"exclude": out("phrase", "كتاب في")}),
            vec![10, 11, 12, 13],
        ),
        ("كتب", json!({"exclude": out("any", "البيت في")}), vec![13]),
        (
            "كتب",
            json!({"exclude": out("any", "مدرسة")}),
            vec![10, 11, 12, 13],
        ),
        (
            "كتب",
            json!({"exclude": [out("any", "البيت")[0], out("phrase", "في كتاب")[0]]}),
            vec![10, 13],
        ),
        // in the mode given: a root takes all of its words
        (
            "في",
            json!({"exclude": [{"mode": "root", "combine": "any", "text": "كاتب"}]}),
            vec![],
        ),
        // with another criterion, a page of what is left
        (
            "كتب",
            json!({"extra": out("any", "في"), "exclude": out("any", "البيت")}),
            vec![10, 12],
        ),
        (
            "كتب",
            json!({"exclude": out("any", "البيت"), "offset": 1, "limit": 1}),
            vec![12],
        ),
    ] {
        let (status, got) = post(api.clone(), "/v1/search", &search_body(text, more.clone())).await;
        assert_eq!(status, StatusCode::OK, "{got}");
        assert_eq!(ids(&got), want, "«{text}» {more}");
        if more.get("limit").is_none() {
            assert_eq!(got["total"].as_u64(), Some(want.len() as u64), "{more}");
        }
    }
    // the tiers of the nearest are counted without them
    let near = json!({"mode": "exact", "combine": "nearest", "text": "في كتاب", "exclude": out("any", "البيت")});
    let (_, got) = post(api.clone(), "/v1/search", &near).await;
    let counted: u64 = got["tiers"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["count"].as_u64().unwrap())
        .sum();
    assert_eq!(Some(counted), got["total"].as_u64(), "{got}");
    assert!(!ids(&got).contains(&11));
    for bad in [
        search_body("", json!({"exclude": out("any", "البيت")})),
        search_body("كتب", json!({"exclude": out("any", " ")})),
    ] {
        let (status, got) = post(api.clone(), "/v1/search", &bad).await;
        assert_eq!(
            (status, got["error"].as_str()),
            (StatusCode::BAD_REQUEST, Some("bad_request")),
            "{bad}"
        );
    }
}

// words typed with their vowel signs are searched with them; in no text so (or their phrase in none), without them, and
// the answer names what was searched so: the words asked, the other criteria, the words to leave out
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn words_whose_vowel_signs_are_in_no_text_are_searched_without_them() {
    let dir = TempDir::new().unwrap();
    let api = router(searching(dir.path()).await);
    let one = |mode: &str, combine: &str, text: &str| json!({"mode": mode, "combine": combine, "text": text});
    let with = |mut q: Value, key: &str, text: &str| {
        q[key] = json!([one("exact", "any", text)]);
        q
    };
    let near = one("exact", "nearest", "في كُتاب");
    for (query, total, unsigned) in [
        // كتب has a fatha on its first letter in the texts
        (one("exact", "any", "كَتب"), 1, json!(null)),
        (one("exact", "any", "كُتب"), 1, json!(["كُتب"])),
        (one("exact", "any", "كُلب"), 0, json!(["كُلب"])),
        // the phrase, though one of its words is found as typed
        (near, 4, json!(["في كُتاب"])),
        (
            with(one("exact", "any", "في"), "extra", "كُتب"),
            1,
            json!(["كُتب"]),
        ),
        (
            with(one("exact", "any", "في"), "exclude", "كُتب"),
            2,
            json!(["كُتب"]),
        ),
        // what is left out leaves none: the words were found with their signs all the same
        (
            with(one("exact", "any", "كَتب"), "exclude", "في"),
            0,
            json!(null),
        ),
        // the other modes ask for no signs
        (one("root", "any", "كُلب"), 0, json!(null)),
    ] {
        let (status, got) = post(api.clone(), "/v1/search", &query).await;
        assert_eq!(status, StatusCode::OK, "{got}");
        assert_eq!(
            (got["total"].as_u64(), &got["unsigned"]),
            (Some(total), &unsigned),
            "{query}: {got}"
        );
    }
}

// what opens the words and names nothing is left out when they are in no text with it, and the answer says what was
// searched; not when the words were each chosen (`all`), nor when they are in a text as they were typed
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn what_opens_the_words_and_names_nothing_is_left_out_when_no_text_has_it() {
    let dir = TempDir::new().unwrap();
    let api = router(searching(dir.path()).await);
    let ask =
        |combine: &str, text: &str| json!({"mode": "exact", "combine": combine, "text": text});
    let bare = post(api.clone(), "/v1/search", &ask("nearest", "كتب"))
        .await
        .1;
    assert!(bare["total"].as_u64() > Some(0), "{bare}");
    for (query, searched) in [
        (ask("nearest", "حديث عن كتب"), json!("كتب")),
        (ask("phrase", "معنى كتب"), json!("كتب")),
        (ask("nearest", "صحة حديث معنى كتب"), json!("كتب")),
        (ask("nearest", "كتب"), json!(null)),
        (ask("all", "حديث عن كتب"), json!(null)),
    ] {
        let (status, got) = post(api.clone(), "/v1/search", &query).await;
        assert_eq!(status, StatusCode::OK, "{got}");
        assert_eq!(got["searched"], searched, "{query}: {got}");
        if !searched.is_null() {
            assert_eq!(got["total"], bare["total"], "{query}");
            assert_eq!(got["hits"], bare["hits"], "{query}");
        }
    }
    // the signs of what is left are kept, or said to be in no text
    let (_, got) = post(api.clone(), "/v1/search", &ask("nearest", "حديث عن كُتب")).await;
    assert_eq!(
        (&got["searched"], &got["unsigned"]),
        (&json!("كُتب"), &json!(["كُتب"])),
        "{got}"
    );
}

// a topic is a criterion of the multi search, with the topics under it (the default) or alone, ANDed with the words
// and on the books asked; a topic alone is a search (no words); the same search with other topics is another search
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_topic_is_a_criterion_of_the_search() {
    let dir = TempDir::new().unwrap();
    let api = router(searching(dir.path()).await);
    let topic = |id: i64, more: Value| {
        let mut t = json!({"id": id});
        if let (Some(t), Some(m)) = (t.as_object_mut(), more.as_object()) {
            t.extend(m.clone());
        }
        t
    };
    for (body, want) in [
        // the topic and those under it: 10, 12 (14 is not a leaf, 99 not a hadith)
        (
            search_body("", json!({"subjects": [topic(1, json!({}))]})),
            (2, vec![10, 12]),
        ),
        (
            search_body("", json!({"subjects": [topic(1, json!({"only": false}))]})),
            (2, vec![10, 12]),
        ),
        (
            search_body("  ", json!({"subjects": [topic(1, json!({"only": true}))]})),
            (1, vec![10]),
        ),
        // ANDed with the words (كتب: 10-13) and with another topic
        (
            search_body("كتب", json!({"subjects": [topic(2, json!({}))]})),
            (1, vec![12]),
        ),
        (
            search_body(
                "",
                json!({"subjects": [topic(1, json!({})), topic(2, json!({}))]}),
            ),
            (1, vec![12]),
        ),
        // and with a criterion of words (البيت: 11)
        (
            search_body(
                "",
                json!({"subjects": [topic(1, json!({}))], "extra": [{"mode": "exact", "combine": "any", "text": "البيت"}]}),
            ),
            (0, vec![]),
        ),
        // the books asked
        (
            search_body(
                "",
                json!({"subjects": [topic(1, json!({}))], "book_ids": [1]}),
            ),
            (2, vec![10, 12]),
        ),
        (
            search_body(
                "",
                json!({"subjects": [topic(1, json!({}))], "book_ids": [2]}),
            ),
            (0, vec![]),
        ),
        // a page of them
        (
            search_body(
                "",
                json!({"subjects": [topic(1, json!({}))], "offset": 1, "limit": 1}),
            ),
            (2, vec![12]),
        ),
        // a topic that does not exist
        (
            search_body("", json!({"subjects": [topic(77, json!({}))]})),
            (0, vec![]),
        ),
        // no words in the main text, a criterion of words: the criterion
        (
            search_body(
                "",
                json!({"extra": [{"mode": "exact", "combine": "any", "text": "البيت"}]}),
            ),
            (1, vec![11]),
        ),
    ] {
        assert_eq!(found(api.clone(), &body).await, want, "{body}");
    }
    // nothing to search for: neither words nor a topic
    for body in [
        search_body("", json!({})),
        search_body(" ", json!({"subjects": []})),
    ] {
        let (status, got) = post(api.clone(), "/v1/search", &body).await;
        assert_eq!(
            (status, got["error"].as_str()),
            (StatusCode::BAD_REQUEST, Some("bad_request")),
            "{body}"
        );
    }
    // an unknown field of a topic is refused
    let (status, _) = post(
        api,
        "/v1/search",
        &search_body("", json!({"subjects": [{"id": 1, "under": true}]})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

// a narrator is a criterion of the multi search: the hadiths with a chain he is in, ANDed with the words, the topics,
// the other narrators and the books; a narrator alone is a search
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_narrator_is_a_criterion_of_the_search() {
    let dir = TempDir::new().unwrap();
    let api = router(searching(dir.path()).await);
    for (body, want) in [
        (
            search_body("", json!({"narrators": [7]})),
            (2, vec![11, 12]),
        ),
        (search_body("", json!({"narrators": [8]})), (1, vec![12])),
        (search_body("", json!({"narrators": [7, 8]})), (1, vec![12])),
        (
            search_body("كتب", json!({"narrators": [7]})),
            (2, vec![11, 12]),
        ),
        (
            search_body("", json!({"narrators": [7], "subjects": [{"id": 1}]})),
            (1, vec![12]),
        ),
        (
            search_body(
                "",
                json!({"narrators": [7], "extra": [{"mode": "exact", "combine": "any", "text": "البيت"}]}),
            ),
            (1, vec![11]),
        ),
        (
            search_body("", json!({"narrators": [7], "book_ids": [2]})),
            (0, vec![]),
        ),
        (search_body("", json!({"narrators": [999]})), (0, vec![])),
    ] {
        assert_eq!(found(api.clone(), &body).await, want, "{body}");
    }
    let (status, got) = post(
        api,
        "/v1/search",
        &search_body("", json!({"narrators": []})),
    )
    .await;
    assert_eq!(
        (status, got["error"].as_str()),
        (StatusCode::BAD_REQUEST, Some("bad_request"))
    );
}

// with no index, the search says no_search; an index that cannot open is reported, not pending forever
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_search_needs_an_index() {
    let f = fixture();
    let (status, body) = post(
        router(f.state.clone()),
        "/v1/search",
        &search_body("x", json!({})),
    )
    .await;
    assert_eq!(
        (status, body["error"].as_str()),
        (StatusCode::SERVICE_UNAVAILABLE, Some("no_search"))
    );
    let dir = TempDir::new().unwrap();
    let state = AppState::open(Config {
        content: ContentSource::Given {
            db: content_db(dir.path()),
            index: Some(dir.path().join("no-index")),
        },
        user_db: dir.path().join("u.db"),
    });
    wait_until(&state, |s| !get_blocking_pending(s)).await;
    let (_, st) = get(router(state), "/v1/status").await;
    assert!(
        st["search"] == false && st["search_error"].is_string(),
        "{st}"
    );
}

// a topic's texts: with the topics under it (the default) or itself alone, in all books or in some; the topics all,
// each with its parent, for a picker
#[tokio::test]
async fn a_topics_texts_come_with_or_without_the_topics_under_it_and_by_books() {
    let f = fixture();
    let api = router(f.state.clone());
    let (status, list) = get(api.clone(), "/v1/subjects").await;
    assert_eq!(status, StatusCode::OK, "{list}");
    assert_eq!(
        list,
        json!([{"id": 1, "title": "الإيمان", "parent_id": 0}, {"id": 2, "title": "الشعب", "parent_id": 1}])
    );
    for (uri, want) in [
        ("/v1/subjects/1/hits", json!([10])),
        ("/v1/subjects/1/hits?only=false", json!([10])),
        ("/v1/subjects/1/hits?only=true", json!([])),
        ("/v1/subjects/2/hits?only=true", json!([10])),
        ("/v1/subjects/1/count", json!({"texts": 1})),
        ("/v1/subjects/99/count", json!({"texts": 0})),
        ("/v1/subjects/1/hits?books=1", json!([10])),
        ("/v1/subjects/1/hits?books=2,3", json!([])),
        ("/v1/subjects/1/hits?books=", json!([10])),
    ] {
        let (status, got) = get(api.clone(), uri).await;
        assert_eq!((status, got), (StatusCode::OK, want), "{uri}");
    }
    for uri in [
        "/v1/subjects/1/hits?only=maybe",
        "/v1/subjects/1/hits?books=x",
    ] {
        assert_eq!(
            get(api.clone(), uri).await.0,
            StatusCode::BAD_REQUEST,
            "{uri}"
        );
    }
}

// ---------- the user's data ----------

// a backup put back: everything the export gave, in place of what user.db held; the loopback server's setting stays
// (a backup's is ignored); a backup whose records do not fit together is a 409 and changes nothing
#[tokio::test]
async fn a_backup_restores_everything_but_the_loopback_setting() {
    let f = fixture();
    let api = router(f.state.clone());
    let app = || api.clone();
    let (_, cat) = post(app(), "/v1/user/categories", &json!({"name": "فوائد"})).await;
    let cat = cat["id"].as_i64().unwrap();
    post(
        app(),
        "/v1/user/comments",
        &json!({"category": cat, "node_id": 10, "label": "ع", "body": "نص"}),
    )
    .await;
    f.state
        .with_user(|u| Ok(u.set_setting("font", "Amiri")?))
        .await
        .unwrap();
    let backup = get(app(), "/v1/user/export").await.1;

    // what user.db holds afterwards: other data, and the loopback server's own setting
    post(app(), "/v1/user/categories", &json!({"name": "أخرى"})).await;
    f.state
        .with_user(|u| Ok(u.set_setting("font", "Lateef")?))
        .await
        .unwrap();
    let mine = Loopback {
        enabled: false,
        port: 1234,
    };
    f.state.with_user(move |u| mine.save(u)).await.unwrap();
    let mut with_theirs = backup.clone();
    with_theirs["settings"]["loopback.port"] = json!("9999");

    let (status, restored) = post(app(), "/v1/user/restore", &with_theirs).await;
    assert_eq!(status, StatusCode::OK, "{restored}");
    assert_eq!(restored, backup, "the answer is the backup");
    assert_eq!(get(app(), "/v1/user/export").await.1, backup);
    let port = f
        .state
        .with_user(|u| Ok(Loopback::read(u)?.port))
        .await
        .unwrap();
    assert_eq!(
        port, 1234,
        "the loopback server's setting is not the backup's"
    );

    let mut broken = backup.clone();
    broken["comments"][0]["category_id"] = json!(99);
    broken["categories"] = json!([]);
    let (status, body) = post(app(), "/v1/user/restore", &broken).await;
    assert_eq!(
        (status, body["error"].as_str()),
        (StatusCode::CONFLICT, Some("conflict")),
        "{body}"
    );
    assert_eq!(
        get(app(), "/v1/user/export").await.1,
        backup,
        "nothing changed"
    );
    let (status, _) = post(app(), "/v1/user/restore", &json!({"categories": []})).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "not a backup");
}

/// What a comment on node 10 of [`content_db`] keeps of its text.
fn text_10() -> Value {
    json!({"book_id": 1, "book_title": "كتاب", "number": "1", "start": "حدثنا"})
}

// a user.db written by version 0.8.1 (its own talib-cli, invented data): opened by this version all of it is there, in
// its place, and each comment has got what tells its text; one on a text content.db does not have is as it was. It can
// be written in, and the next start finds the same
#[tokio::test]
async fn the_data_of_an_earlier_version_are_all_there() {
    let dir = TempDir::new().unwrap();
    let old = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/user-0.8.1.db");
    std::fs::copy(old, dir.path().join("user.db")).unwrap();
    let state = ready(dir.path());
    let status = get(router(state.clone()), "/v1/status").await.1;
    assert_eq!(
        (&status["user"], &status["user_error"]),
        (&json!(true), &Value::Null)
    );
    let all = get(router(state.clone()), "/v1/user/export").await.1;
    let at = "2026-12-27T19:25:24Z";
    assert_eq!(
        all["categories"],
        json!([
            {"id": 1, "parent_id": null, "name": "فوائد", "source_id": null},
            {"id": 2, "parent_id": 1, "name": "فوائد الصلاة", "source_id": null},
            {"id": 3, "parent_id": null, "name": "للمراجعة", "source_id": null}
        ])
    );
    assert_eq!(
        all["comments"],
        json!([
            {"id": 1, "category_id": 1, "node_id": 10, "label": "ملاحظة", "body": "تعليق أول\nوسطر ثان",
             "node_known": null, "created_at": at, "text": text_10()},
            {"id": 2, "category_id": 2, "node_id": 11, "label": "", "body": "تعليق في التصنيف الداخلي",
             "node_known": null, "created_at": at,
             "text": {"book_id": 1, "book_title": "كتاب", "number": null, "start": "باب"}},
            {"id": 3, "category_id": 3, "node_id": 999_999_999, "label": "", "body": "تعليق على نص لا وجود له",
             "node_known": null, "created_at": at, "text": null}
        ])
    );
    assert_eq!(
        all["scopes"],
        json!([{"id": 1, "name": "الصحيحان", "book_kind": 0, "definition": "{\"books\":[1,2]}"}])
    );
    let settings = get(router(state.clone()), "/v1/settings").await.1;
    assert_eq!(settings["loopback"]["port"], 4567);

    let (status, _) = post(
        router(state.clone()),
        "/v1/user/comments",
        &json!({"category": 2, "node_id": 10, "label": "", "body": ""}),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let now = get(router(state.clone()), "/v1/user/export").await.1;
    assert_eq!(now["comments"][3]["text"], text_10());
    drop(state);
    let again = AppState::open(Config {
        content: ContentSource::Given {
            db: dir.path().join("content.db"),
            index: None,
        },
        user_db: dir.path().join("user.db"),
    });
    assert_eq!(get(router(again), "/v1/user/export").await.1, now);
}

// a comment is saved with what tells its text; changed, it keeps it; a backup carries it as it is, and one of a
// version up to 0.8.3, without it, restores and gets it
#[tokio::test]
async fn a_comment_keeps_what_tells_its_text() {
    let f = fixture();
    let api = router(f.state.clone());
    let app = || api.clone();
    post(app(), "/v1/user/categories", &json!({"name": "فوائد"})).await;
    for (node, body) in [(10, "نص"), (999, "على نص لا وجود له")] {
        let c = json!({"category": 1, "node_id": node, "label": "", "body": body});
        assert_eq!(
            post(app(), "/v1/user/comments", &c).await.0,
            StatusCode::CREATED
        );
    }
    let change = json!({"id": 1, "label": "ع", "body": "نص آخر"});
    assert_eq!(
        post(app(), "/v1/user/comments/update", &change).await.0,
        StatusCode::OK
    );
    let mut backup = get(app(), "/v1/user/export").await.1;
    assert_eq!(backup["comments"][0]["text"], text_10());
    assert_eq!(backup["comments"][1]["text"], Value::Null);

    // as other books would have it: the comment's own stands
    backup["comments"][0]["text"]["start"] = json!("كما كان في كتاب آخر");
    let restored = post(app(), "/v1/user/restore", &backup).await.1;
    assert_eq!(restored, backup);

    let mut older = backup.clone();
    for c in older["comments"].as_array_mut().unwrap() {
        c.as_object_mut().unwrap().remove("text");
    }
    let (status, restored) = post(app(), "/v1/user/restore", &older).await;
    assert_eq!(status, StatusCode::OK, "{restored}");
    assert_eq!(restored["comments"][0]["text"], text_10());
    assert_eq!(restored["comments"][1]["text"], Value::Null);
}

// a backup larger than axum's 2 MB for a body (2,000 comments of a kilobyte, as a long-time user may have) is put
// back whole: the export's own answer must restore; only past RESTORE_LIMIT is a backup refused
#[tokio::test]
async fn a_backup_of_thousands_of_comments_restores() {
    let f = fixture();
    let api = router(f.state.clone());
    let app = || api.clone();
    // over the 2 MB by a fifth, no more, and each written out or parsed once here: in a debug build every MB costs
    // (3,000 comments, sent through `post` and the answer written out again for its message, took 1.4 s)
    let body = "فائدة في الإسناد والمتن. ".repeat(25);
    let comments: Vec<Value> = (1..=2000)
        .map(|i| {
            json!({"id": i, "category_id": 1, "node_id": 10, "label": "", "body": body,
                   "node_known": null, "created_at": "2026-12-20T00:00:00Z"})
        })
        .collect();
    let backup = json!({
        "categories": [{"id": 1, "parent_id": null, "name": "فوائد", "source_id": null}],
        "comments": comments, "scopes": [], "settings": {}, "import_log": []
    });
    let text = backup.to_string();
    let bytes = text.len();
    assert!(
        bytes > 2 << 20 && bytes < talib_api::RESTORE_LIMIT,
        "{bytes}"
    );
    let (status, _, answer) = send(app(), post_text("/v1/user/restore", text)).await;
    assert_eq!(
        status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&answer[..answer.len().min(200)])
    );
    let restored: Value = serde_json::from_slice(&answer).unwrap();
    assert_eq!(restored["comments"].as_array().map(Vec::len), Some(2000));
    // another write keeps axum's limit
    let big = json!({"name": "x".repeat(3 << 20)});
    let (status, err) = post(app(), "/v1/user/categories", &big).await;
    assert_eq!(
        (status, err["error"].as_str()),
        (StatusCode::BAD_REQUEST, Some("bad_request"))
    );
}

// categories, comments and scopes: added, read, changed, deleted, exported; a missing one is a 404, a constraint a 409
#[tokio::test]
async fn user_data_round_trip() {
    let f = fixture();
    let api = router(f.state.clone());
    let app = || api.clone();
    let (status, cat) = post(app(), "/v1/user/categories", &json!({"name": "فوائد"})).await;
    assert_eq!(status, StatusCode::CREATED, "{cat}");
    let cat = cat["id"].as_i64().unwrap();
    assert_eq!(
        get(app(), "/v1/user/categories").await.1,
        json!([{"id": cat, "parent_id": null, "name": "فوائد", "source_id": null}])
    );
    let (status, c) = post(
        app(),
        "/v1/user/comments",
        &json!({"category": cat, "node_id": 10, "label": "ع", "body": "نص"}),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let c = c["id"].as_i64().unwrap();
    assert_eq!(
        get(app(), "/v1/user/comments?node=10").await.1[0]["body"],
        "نص"
    );
    assert_eq!(
        post(
            app(),
            "/v1/user/comments/update",
            &json!({"id": c, "label": "ع", "body": "جديد"})
        )
        .await
        .1,
        json!({"id": c})
    );
    assert_eq!(
        get(app(), "/v1/user/comments?node=10").await.1[0]["body"],
        "جديد"
    );
    let (status, body) = post(
        app(),
        "/v1/user/comments",
        &json!({"category": 99, "node_id": 1, "label": "", "body": "x"}),
    )
    .await;
    assert_eq!(
        (status, body["error"].as_str()),
        (StatusCode::CONFLICT, Some("conflict")),
        "an unknown category"
    );
    let (_, sc) = post(
        app(),
        "/v1/user/scopes",
        &json!({"name": "مجال", "book_kind": 0, "definition": "<x/>"}),
    )
    .await;
    let sc = sc["id"].as_i64().unwrap();
    assert_eq!(get(app(), "/v1/user/scopes").await.1[0]["name"], "مجال");
    let (status, body) = post(
        app(),
        "/v1/user/scopes",
        &json!({"name": "مجال", "book_kind": 0, "definition": ""}),
    )
    .await;
    assert_eq!(
        (status, body["error"].as_str()),
        (StatusCode::CONFLICT, Some("name_taken")),
        "a name taken"
    );
    let (status, body) = post(
        app(),
        "/v1/user/scopes",
        &json!({"name": " مجال ", "book_kind": 0, "definition": ""}),
    )
    .await;
    assert_eq!(
        (status, body["error"].as_str()),
        (StatusCode::CONFLICT, Some("name_taken")),
        "a name taken, with spaces around it"
    );
    // the export holds everything but the loopback server's setting
    f.state
        .with_user(|u| {
            Loopback {
                enabled: false,
                port: 1234,
            }
            .save(u)
        })
        .await
        .unwrap();
    f.state
        .with_user(|u| Ok(u.set_setting("font", "Amiri")?))
        .await
        .unwrap();
    let all = get(app(), "/v1/user/export").await.1;
    assert_eq!(
        (
            all["comments"].as_array().unwrap().len(),
            &all["scopes"][0]["name"]
        ),
        (1, &json!("مجال"))
    );
    assert_eq!(all["settings"], json!({"font": "Amiri"}));
    for (uri, id) in [
        ("/v1/user/scopes/delete", sc),
        ("/v1/user/comments/delete", c),
        ("/v1/user/categories/delete", cat),
    ] {
        assert_eq!(
            post(app(), uri, &json!({"id": id})).await,
            (StatusCode::OK, json!({"id": id})),
            "{uri}"
        );
        assert_eq!(
            post(app(), uri, &json!({"id": id})).await.0,
            StatusCode::NOT_FOUND,
            "{uri} again"
        );
    }
    assert_eq!(
        post(
            app(),
            "/v1/user/comments/update",
            &json!({"id": c, "label": "", "body": ""})
        )
        .await
        .0,
        StatusCode::NOT_FOUND
    );
    // a body that is not the one asked for
    for (uri, body) in [
        ("/v1/user/categories", json!({"name": "x", "colour": 1})),
        ("/v1/user/comments", json!({"category": 1})),
        ("/v1/user/comments/delete", json!({"id": "x"})),
    ] {
        assert_eq!(
            post(app(), uri, &body).await.0,
            StatusCode::BAD_REQUEST,
            "{uri} {body}"
        );
    }
    assert_eq!(
        get(app(), "/v1/user/comments").await.0,
        StatusCode::BAD_REQUEST,
        "no node"
    );
}

// a category's name is its own: adding or renaming to another's is a 409 `name_taken` (compared trimmed); renaming
// to its own name is allowed; categories of one name already in user.db (a backup's) are listed and work
#[tokio::test]
async fn a_category_name_in_use_is_refused() {
    let f = fixture();
    let api = router(f.state.clone());
    let app = || api.clone();
    let id = |v: &Value| v["id"].as_i64().unwrap();
    let (status, a) = post(app(), "/v1/user/categories", &json!({"name": " تصنيف "})).await;
    assert_eq!(status, StatusCode::CREATED, "{a}");
    let a = id(&a);
    for name in ["تصنيف", "  تصنيف\n"] {
        let (status, body) = post(app(), "/v1/user/categories", &json!({"name": name})).await;
        assert_eq!(
            (status, body),
            (
                StatusCode::CONFLICT,
                json!({"error": "name_taken", "message": "a category named «تصنيف» already exists"})
            ),
            "{name:?}"
        );
    }
    let (_, b) = post(app(), "/v1/user/categories", &json!({"name": "آخر"})).await;
    let b = id(&b);
    let rename = |id: i64, name: &str| {
        let body = json!({"id": id, "name": name});
        let api = app();
        async move { post(api, "/v1/user/categories/update", &body).await }
    };
    let (status, body) = rename(b, "تصنيف").await;
    assert_eq!(
        (status, body["error"].as_str()),
        (StatusCode::CONFLICT, Some("name_taken"))
    );
    assert_eq!(
        rename(b, " آخر ").await,
        (StatusCode::OK, json!({"id": b})),
        "its own name"
    );
    assert_eq!(rename(b, "ثالث").await, (StatusCode::OK, json!({"id": b})));
    assert_eq!(rename(99, "رابع").await.0, StatusCode::NOT_FOUND);
    assert_eq!(
        get(app(), "/v1/user/categories").await.1,
        json!([
            {"id": a, "parent_id": null, "name": "تصنيف", "source_id": null},
            {"id": b, "parent_id": null, "name": "ثالث", "source_id": null}
        ])
    );
    // two of one name, as a backup may hold them: listed, a comment goes in each,
    // one keeps its name, a third of it is refused
    let backup = json!({
        "categories": [
            {"id": 1, "parent_id": null, "name": "مكرر", "source_id": "4"},
            {"id": 2, "parent_id": null, "name": "مكرر", "source_id": "5"}
        ],
        "comments": [], "scopes": [], "settings": {}, "import_log": []
    });
    assert_eq!(
        post(app(), "/v1/user/restore", &backup).await.0,
        StatusCode::OK
    );
    let listed = get(app(), "/v1/user/categories").await.1;
    assert_eq!(
        (listed[0]["name"].as_str(), listed[1]["name"].as_str()),
        (Some("مكرر"), Some("مكرر"))
    );
    for cat in [1, 2] {
        let (status, _) = post(
            app(),
            "/v1/user/comments",
            &json!({"category": cat, "node_id": 10, "label": "", "body": format!("في {cat}")}),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
    }
    assert_eq!(
        get(app(), "/v1/user/comments?node=10")
            .await
            .1
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        rename(1, "مكرر").await,
        (StatusCode::OK, json!({"id": 1})),
        "its own name, shared"
    );
    assert_eq!(
        post(app(), "/v1/user/categories", &json!({"name": "مكرر"}))
            .await
            .0,
        StatusCode::CONFLICT
    );
}

// a category moves under another of the user's and back to the top; under itself or one it holds is a 409 `cycle`;
// an unknown one is a 404, an unknown parent a 409 `conflict`
#[tokio::test]
async fn a_category_moves_and_a_cycle_is_refused() {
    let f = fixture();
    let api = router(f.state.clone());
    let app = || api.clone();
    let add = |parent: Option<i64>, name: &str| {
        let body = json!({"parent": parent, "name": name});
        let api = app();
        async move {
            post(api, "/v1/user/categories", &body).await.1["id"]
                .as_i64()
                .unwrap()
        }
    };
    let mv = |id: i64, parent: Option<i64>| {
        let body = json!({"id": id, "parent": parent});
        let api = app();
        async move { post(api, "/v1/user/categories/move", &body).await }
    };
    let a = add(None, "أ").await;
    let b = add(None, "ب").await;
    let b1 = add(Some(b), "ب١").await;
    assert_eq!(mv(b, Some(a)).await, (StatusCode::OK, json!({"id": b})));
    let parents = || {
        let api = app();
        async move {
            get(api, "/v1/user/categories")
                .await
                .1
                .as_array()
                .unwrap()
                .iter()
                .map(|c| c["parent_id"].as_i64())
                .collect::<Vec<_>>()
        }
    };
    assert_eq!(parents().await, [None, Some(a), Some(b)]);
    for (id, parent) in [(a, a), (a, b), (a, b1), (b, b1)] {
        let (status, body) = mv(id, Some(parent)).await;
        assert_eq!(
            (status, body),
            (
                StatusCode::CONFLICT,
                json!({"error": "cycle", "message": format!("category {id} cannot go under category {parent}: it is that category or holds it")})
            ),
            "{id} under {parent}"
        );
    }
    assert_eq!(parents().await, [None, Some(a), Some(b)], "nothing moved");
    assert_eq!(
        mv(b, None).await,
        (StatusCode::OK, json!({"id": b})),
        "to the top"
    );
    assert_eq!(parents().await, [None, None, Some(b)]);
    // the parent left out is the top too
    assert_eq!(
        post(app(), "/v1/user/categories/move", &json!({"id": b1})).await,
        (StatusCode::OK, json!({"id": b1}))
    );
    assert_eq!(parents().await, [None, None, None]);
    assert_eq!(mv(99, None).await.0, StatusCode::NOT_FOUND);
    assert_eq!(mv(99, Some(99)).await.0, StatusCode::NOT_FOUND);
    let (status, body) = mv(b, Some(99)).await;
    assert_eq!(
        (status, body["error"].as_str()),
        (StatusCode::CONFLICT, Some("conflict"))
    );
    assert_eq!(
        post(
            app(),
            "/v1/user/categories/move",
            &json!({"id": b, "parent": 1, "x": 1})
        )
        .await
        .0,
        StatusCode::BAD_REQUEST
    );
}

// a comment's update moves it to another category when one is given; left out, it stays; an unknown one is a 409
#[tokio::test]
async fn a_comment_moves_to_another_category() {
    let f = fixture();
    let api = router(f.state.clone());
    let app = || api.clone();
    let cat = |name: &str| {
        let body = json!({"name": name});
        let api = app();
        async move {
            post(api, "/v1/user/categories", &body).await.1["id"]
                .as_i64()
                .unwrap()
        }
    };
    let (a, b) = (cat("أ").await, cat("ب").await);
    let (_, made) = post(
        app(),
        "/v1/user/comments",
        &json!({"category": a, "node_id": 10, "label": "ل", "body": "نص"}),
    )
    .await;
    let id = made["id"].as_i64().unwrap();
    let update = |body: Value| {
        let api = app();
        async move { post(api, "/v1/user/comments/update", &body).await }
    };
    let now = || {
        let api = app();
        async move {
            let c = get(api, "/v1/user/comments?node=10").await.1[0].clone();
            (
                c["category_id"].as_i64().unwrap(),
                c["body"].as_str().unwrap().to_owned(),
            )
        }
    };
    assert_eq!(
        update(json!({"id": id, "category": b, "label": "ل", "body": "نص٢"})).await,
        (StatusCode::OK, json!({"id": id}))
    );
    assert_eq!(now().await, (b, "نص٢".to_owned()));
    assert_eq!(
        update(json!({"id": id, "label": "ل", "body": "نص٣"}))
            .await
            .0,
        StatusCode::OK
    );
    assert_eq!(now().await, (b, "نص٣".to_owned()), "left out, it stays");
    let (status, body) = update(json!({"id": id, "category": 99, "label": "", "body": "x"})).await;
    assert_eq!(
        (status, body["error"].as_str()),
        (StatusCode::CONFLICT, Some("conflict"))
    );
    assert_eq!(now().await, (b, "نص٣".to_owned()), "nothing changed");
}

// a scope's name and books change; another scope's name is a 409 `name_taken`, its own is allowed
#[tokio::test]
async fn a_scope_is_edited() {
    let f = fixture();
    let api = router(f.state.clone());
    let app = || api.clone();
    let mut ids = Vec::new();
    for name in ["أ", "ب"] {
        let (status, made) = post(
            app(),
            "/v1/user/scopes",
            &json!({"name": name, "book_kind": 0, "definition": "{\"books\":[1]}"}),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
        ids.push(made["id"].as_i64().unwrap());
    }
    let update = |id: i64, name: &str, definition: &str| {
        let body = json!({"id": id, "name": name, "book_kind": 0, "definition": definition});
        let api = app();
        async move { post(api, "/v1/user/scopes/update", &body).await }
    };
    assert_eq!(
        update(ids[0], " ج ", "{\"books\":[1,2]}").await,
        (StatusCode::OK, json!({"id": ids[0]}))
    );
    let (status, body) = update(ids[1], "ج", "").await;
    assert_eq!(
        (status, body),
        (
            StatusCode::CONFLICT,
            json!({"error": "name_taken", "message": "a scope named «ج» already exists"})
        )
    );
    assert_eq!(
        update(ids[1], " ب", "{\"books\":[3]}").await.0,
        StatusCode::OK,
        "its own name"
    );
    assert_eq!(update(99, "د", "").await.0, StatusCode::NOT_FOUND);
    assert_eq!(
        get(app(), "/v1/user/scopes").await.1,
        json!([
            {"id": ids[0], "name": "ج", "book_kind": 0, "definition": "{\"books\":[1,2]}"},
            {"id": ids[1], "name": "ب", "book_kind": 0, "definition": "{\"books\":[3]}"}
        ])
    );
}

// the backup the window makes of the present data before it restores another: whole, with what the window adds, beside
// user.db, and each in a file of its own; it restores, and one without what the window adds (of before 0.9) too
#[tokio::test]
async fn a_kept_backup_is_a_file_of_its_own_that_restores() {
    let dir = TempDir::new().unwrap();
    let state = ready(dir.path());
    let api = router(state);
    let app = || api.clone();
    let backup = json!({
        "categories": [{"id": 1, "parent_id": null, "name": "فوائد", "source_id": null}],
        "comments": [{"id": 1, "category_id": 1, "node_id": 10, "label": "", "body": "نص",
                      "node_known": null, "created_at": "2026-12-20T00:00:00Z", "text": text_10()}],
        "scopes": [], "settings": {}, "import_log": [],
        "saved_at": "2026-12-27T00:00:00Z", "window": {"talib.recent": "[]"}
    });
    let mut files = BTreeSet::new();
    for _ in 0..2 {
        let (status, kept) = post(app(), "/v1/user/keep", &backup).await;
        assert_eq!(status, StatusCode::OK, "{kept}");
        let path = Path::new(kept["path"].as_str().unwrap()).to_path_buf();
        assert_eq!(path.parent().unwrap().file_name().unwrap(), "backups");
        let written: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(written, backup);
        files.insert(path);
    }
    assert_eq!(files.len(), 2, "{files:?}");
    // nothing of the user's changed by it
    assert_eq!(get(app(), "/v1/user/categories").await.1, json!([]));
    let mut older = backup.clone();
    for key in ["saved_at", "window"] {
        older.as_object_mut().unwrap().remove(key);
    }
    for b in [&backup, &older] {
        let (status, restored) = post(app(), "/v1/user/restore", b).await;
        assert_eq!(status, StatusCode::OK, "{restored}");
        assert_eq!(restored["comments"], backup["comments"]);
        // the window's own are not user.db's
        assert_eq!(
            (&restored["saved_at"], &restored["window"]),
            (&Value::Null, &Value::Null)
        );
    }
}

// a user.db that cannot open leaves the content answering; the user's data says why (503 user)
#[tokio::test]
async fn a_user_db_that_cannot_open_leaves_the_app_running_and_says_why() {
    let dir = TempDir::new().unwrap();
    let bad = dir.path().join("user.db");
    std::fs::write(&bad, b"not sqlite at all").unwrap();
    let state = AppState::open(Config {
        content: ContentSource::Given {
            db: content_db(dir.path()),
            index: None,
        },
        user_db: bad,
    });
    let (_, st) = get(router(state.clone()), "/v1/status").await;
    assert!(
        st["user"] == false && st["user_error"].as_str().unwrap().contains("user.db"),
        "{st}"
    );
    assert_eq!(
        get(router(state.clone()), "/v1/books/1").await.1["title"],
        "كتاب"
    );
    let (status, body) = get(router(state.clone()), "/v1/user/comments?node=1").await;
    assert_eq!(
        (status, body["error"].as_str()),
        (StatusCode::SERVICE_UNAVAILABLE, Some("user"))
    );
    assert!(
        body["message"]
            .as_str()
            .unwrap()
            .contains("no user.db is open: "),
        "{body}"
    );
    // and the loopback server stays off
    state.start_loopback().await.unwrap();
    assert_eq!(state.loopback().address().await, None);
}

// a user.db that a newer version wrote is not opened: the status and the user's routes say that it is newer, and the file
// stays as it was
#[tokio::test]
async fn a_user_db_of_a_newer_version_is_said_and_left_as_it_is() {
    let dir = TempDir::new().unwrap();
    let file = dir.path().join("user.db");
    std::fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/user-0.8.1.db"),
        &file,
    )
    .unwrap();
    rusqlite::Connection::open(&file)
        .unwrap()
        .execute_batch("PRAGMA journal_mode = WAL; PRAGMA user_version = 99")
        .unwrap();
    let before = std::fs::read(&file).unwrap();
    let state = ready(dir.path());
    let (_, st) = get(router(state.clone()), "/v1/status").await;
    assert_eq!(
        (&st["user"], &st["user_newer"], st["user_error"].is_string()),
        (&json!(false), &json!(true), true),
        "{st}"
    );
    let write = json!({"parent": null, "name": "ج"});
    for (status, body) in [
        get(router(state.clone()), "/v1/user/export").await,
        post(router(state.clone()), "/v1/user/categories", &write).await,
    ] {
        assert_eq!(
            (status, body["error"].as_str()),
            (StatusCode::SERVICE_UNAVAILABLE, Some("user_newer")),
            "{body}"
        );
    }
    drop(state);
    assert_eq!(std::fs::read(&file).unwrap(), before);
}

// ---------- the loopback server and its guards ----------

// off by default, on the default port the settings show
#[tokio::test]
async fn the_loopback_is_off_by_default() {
    let f = fixture();
    f.state.start_loopback().await.unwrap();
    assert_eq!(f.state.loopback().address().await, None);
    let (status, body) = get(router(f.state.clone()), "/v1/settings").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body,
        json!({"loopback": {"enabled": false, "port": 28462, "running": false}})
    );
}

// turned on in user.db, but its port taken by another program as the app starts: the launch says why (it goes on
// without the server), and the settings say it is on and not running, so the window can tell the person
#[tokio::test]
async fn a_loopback_whose_port_is_taken_at_launch_is_on_and_not_running() {
    let f = fixture();
    let busy = std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = busy.local_addr().unwrap().port();
    f.state
        .with_user(move |u| {
            Loopback {
                enabled: true,
                port,
            }
            .save(u)
        })
        .await
        .unwrap();
    let e = f.state.start_loopback().await.unwrap_err();
    assert!(matches!(e, ApiError::Conflict(_)), "{e}");
    let (_, body) = get(router(f.state.clone()), "/v1/settings").await;
    assert_eq!(
        body["loopback"],
        json!({"enabled": true, "port": port, "running": false})
    );
    // the port free again, turning it on starts it
    drop(busy);
    let (status, body) = post(
        router(f.state.clone()),
        "/v1/settings",
        &json!({"loopback": {"enabled": true}}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["loopback"]["running"], true);
    f.state
        .loopback()
        .apply(
            &f.state,
            Loopback {
                enabled: false,
                port,
            },
            async || Ok(()),
        )
        .await
        .unwrap();
}

/// A port free at the time of asking.
fn free_port() -> u16 {
    std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

/// A raw HTTP/1.1 GET on a socket: the status line's code and the whole answer.
async fn raw(addr: SocketAddr, host: &str, path: &str) -> (u16, String) {
    raw_request(
        addr,
        &format!("GET {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n"),
    )
    .await
}

/// A raw HTTP/1.1 JSON POST on a socket, kept alive as curl does; the answer within 10 s or the test fails.
async fn raw_post(addr: SocketAddr, path: &str, body: &Value) -> (u16, String) {
    let body = body.to_string();
    let req = format!(
        "POST {path} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
        addr.port(),
        body.len()
    );
    let answer = tokio::time::timeout(Duration::from_secs(10), raw_request(addr, &req)).await;
    answer.unwrap_or_else(|_| panic!("no answer in 10 s to POST {path} {body}"))
}

/// Writes `req` and reads until the server closes the connection.
async fn raw_request(addr: SocketAddr, req: &str) -> (u16, String) {
    let mut s = TcpStream::connect(addr).await.unwrap();
    s.write_all(req.as_bytes()).await.unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).await.unwrap();
    let code = out
        .split(' ')
        .nth(1)
        .and_then(|c| c.parse().ok())
        .unwrap_or(0);
    (code, out)
}

fn saved(user: &Path) -> Loopback {
    Loopback::read(&UserDb::open(user).unwrap()).unwrap()
}

// switched on in the settings, on the port they show, on 127.0.0.1 only, behind the Host guard; switched off,
// gone; kept in user.db and applied at the next launch
#[tokio::test]
async fn the_loopback_switched_on_listens_on_127_0_0_1_only() {
    let dir = TempDir::new().unwrap();
    let state = ready(dir.path());
    let user = dir.path().join("user.db");
    let port = free_port();
    let (status, body) = post(
        router(state.clone()),
        "/v1/settings",
        &json!({"loopback": {"enabled": true, "port": port}}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let addr = state.loopback().address().await.unwrap();
    assert_eq!(
        addr,
        SocketAddr::from((Ipv4Addr::LOCALHOST, port)),
        "loopback only, never the LAN"
    );
    let (code, answer) = raw(addr, &format!("127.0.0.1:{port}"), "/v1/status").await;
    assert_eq!(code, 200, "{answer}");
    assert!(
        !answer.to_lowercase().contains("access-control-"),
        "no CORS header: {answer}"
    );
    assert_eq!(
        raw(addr, &format!("localhost:{port}"), "/v1/nodes/10")
            .await
            .0,
        200
    );
    let (code, answer) = raw(addr, &format!("evil.example:{port}"), "/v1/status").await;
    assert_eq!(code, 403, "{answer}");
    assert!(answer.contains("forbidden_host"));
    assert_eq!(
        saved(&user),
        Loopback {
            enabled: true,
            port
        },
        "kept in user.db"
    );
    assert_eq!(
        post(
            router(state.clone()),
            "/v1/settings",
            &json!({"loopback": {"enabled": false}})
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(state.loopback().address().await, None);
    assert!(
        TcpStream::connect(addr).await.is_err(),
        "the port is closed"
    );
    assert_eq!(
        saved(&user),
        Loopback {
            enabled: false,
            port
        }
    );
    // the next launch reads the setting from user.db and starts the server it says
    Loopback {
        enabled: true,
        port,
    }
    .save(&UserDb::open(&user).unwrap())
    .unwrap();
    let next = AppState::open(Config {
        content: ContentSource::Given {
            db: dir.path().join("content.db"),
            index: None,
        },
        user_db: user,
    });
    next.start_loopback().await.unwrap();
    assert_eq!(next.loopback().address().await, Some(addr));
    assert_eq!(
        raw(addr, &format!("127.0.0.1:{port}"), "/v1/status")
            .await
            .0,
        200
    );
    next.loopback()
        .apply(
            &next,
            Loopback {
                enabled: false,
                port,
            },
            async || Ok(()),
        )
        .await
        .unwrap();
}

// switched off, its port is closed by the time the change returns, not a moment later: the same port can be taken
// again at once (nothing awaited in between, so the server's own task has not run since)
#[tokio::test]
async fn the_loopback_switched_off_has_closed_its_port_when_the_change_returns() {
    let f = fixture();
    let s = &f.state;
    let on = Loopback {
        enabled: true,
        port: 0,
    };
    let addr = s
        .loopback()
        .apply(s, on, async || Ok(()))
        .await
        .unwrap()
        .unwrap();
    let off = Loopback {
        enabled: false,
        port: addr.port(),
    };
    s.loopback().apply(s, off, async || Ok(())).await.unwrap();
    std::net::TcpListener::bind(addr).expect("the port is free again");
}

// moved, then switched off, by a request it serves itself: each answers 200 at once, is in user.db, and has taken
// effect when the answer arrives
#[tokio::test]
async fn the_loopback_changed_through_itself_answers_and_is_saved() {
    let dir = TempDir::new().unwrap();
    let state = ready(dir.path());
    let user = dir.path().join("user.db");
    let first = free_port();
    assert_eq!(
        post(
            router(state.clone()),
            "/v1/settings",
            &json!({"loopback": {"enabled": true, "port": first}})
        )
        .await
        .0,
        StatusCode::OK
    );
    let old = SocketAddr::from((Ipv4Addr::LOCALHOST, first));
    let port = free_port();
    let (code, answer) = raw_post(old, "/v1/settings", &json!({"loopback": {"port": port}})).await;
    assert_eq!(code, 200, "{answer}");
    let body: Value = serde_json::from_str(answer.split("\r\n\r\n").nth(1).unwrap()).unwrap();
    assert_eq!(
        body["loopback"],
        json!({"enabled": true, "port": port, "running": true}),
        "{answer}"
    );
    assert_eq!(
        saved(&user),
        Loopback {
            enabled: true,
            port
        },
        "saved"
    );
    let new = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    assert_eq!(state.loopback().address().await, Some(new));
    assert!(
        TcpStream::connect(old).await.is_err(),
        "the old port is closed"
    );
    let (code, answer) = raw_post(
        new,
        "/v1/settings",
        &json!({"loopback": {"enabled": false}}),
    )
    .await;
    assert_eq!(code, 200, "{answer}");
    assert_eq!(
        saved(&user),
        Loopback {
            enabled: false,
            port
        },
        "saved"
    );
    assert_eq!(state.loopback().address().await, None);
    // the settings are not left locked: the next change goes through
    let on = json!({"loopback": {"enabled": true}});
    let res = tokio::time::timeout(
        Duration::from_secs(10),
        post(router(state.clone()), "/v1/settings", &on),
    );
    assert_eq!(res.await.unwrap().0, StatusCode::OK);
    assert_eq!(
        raw_post(
            new,
            "/v1/settings",
            &json!({"loopback": {"enabled": false}})
        )
        .await
        .0,
        200
    );
}

// a port that cannot be listened on is a 409, and nothing changes; a save that fails changes nothing either
#[tokio::test]
async fn the_loopback_on_a_busy_port_changes_nothing() {
    let f = fixture();
    let state = &f.state;
    let busy = std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = busy.local_addr().unwrap().port();
    let (status, body) = post(
        router(state.clone()),
        "/v1/settings",
        &json!({"loopback": {"enabled": true, "port": port}}),
    )
    .await;
    assert_eq!(
        (status, body["error"].as_str()),
        (StatusCode::CONFLICT, Some("conflict"))
    );
    assert_eq!(state.loopback().address().await, None);
    assert_eq!(
        get(router(state.clone()), "/v1/settings").await.1["loopback"],
        json!({"enabled": false, "port": 28462, "running": false})
    );
    let first = free_port();
    state
        .loopback()
        .apply(
            state,
            Loopback {
                enabled: true,
                port: first,
            },
            async || Ok(()),
        )
        .await
        .unwrap();
    let err = state
        .loopback()
        .apply(
            state,
            Loopback {
                enabled: true,
                port,
            },
            async || Ok(()),
        )
        .await
        .unwrap_err();
    assert!(err.to_string().contains(&port.to_string()));
    assert_eq!(
        state.loopback().address().await.map(|a| a.port()),
        Some(first)
    );
    let other = free_port();
    let fail = async || Err(talib_api::ApiError::Internal("user.db is read-only".into()));
    assert!(
        state
            .loopback()
            .apply(
                state,
                Loopback {
                    enabled: true,
                    port: other
                },
                fail
            )
            .await
            .is_err()
    );
    assert_eq!(
        state.loopback().address().await.map(|a| a.port()),
        Some(first)
    );
    assert!(
        TcpStream::connect((Ipv4Addr::LOCALHOST, other))
            .await
            .is_err(),
        "the new port was let go"
    );
    state
        .loopback()
        .apply(
            state,
            Loopback {
                enabled: false,
                port: first,
            },
            async || Ok(()),
        )
        .await
        .unwrap();
}

// two changes at once take effect one at a time, each on top of the other: "off" and "move" sent together end off,
// on the new port, whichever runs first
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn concurrent_settings_changes_never_lose_one() {
    let f = fixture();
    let state = f.state.clone();
    let first = free_port();
    assert_eq!(
        post(
            router(state.clone()),
            "/v1/settings",
            &json!({"loopback": {"enabled": true, "port": first}})
        )
        .await
        .0,
        StatusCode::OK
    );
    let (open, held) = tokio::sync::oneshot::channel::<()>();
    let in_progress = {
        let state = state.clone();
        tokio::spawn(async move {
            let save = async || {
                held.await
                    .map_err(|e| talib_api::ApiError::Internal(e.to_string()))
            };
            state
                .loopback()
                .apply(
                    &state,
                    Loopback {
                        enabled: true,
                        port: first,
                    },
                    save,
                )
                .await
        })
    };
    let port = free_port();
    let change = |c: Value| {
        let app = router(state.clone());
        tokio::spawn(async move { post(app, "/v1/settings", &c).await.0 })
    };
    let off = change(json!({"loopback": {"enabled": false}}));
    let moved = change(json!({"loopback": {"port": port}}));
    for _ in 0..1000 {
        tokio::task::yield_now().await;
    }
    open.send(()).unwrap();
    in_progress.await.unwrap().unwrap();
    assert_eq!(
        (off.await.unwrap(), moved.await.unwrap()),
        (StatusCode::OK, StatusCode::OK)
    );
    assert_eq!(
        state.with_user(|u| Loopback::read(u)).await.unwrap(),
        Loopback {
            enabled: false,
            port
        },
        "the off is kept"
    );
    assert_eq!(
        state.loopback().address().await,
        None,
        "and nothing listens"
    );
}

// port 0 and what is not a change are refused
#[tokio::test]
async fn the_settings_refuse_what_is_not_a_change() {
    let f = fixture();
    for body in [
        json!({"theme": "dark"}),
        json!({"loopback": {"port": 0}}),
        json!({"loopback": {"port": "x"}}),
        json!({"loopback": {"enabled": true, "host": "0.0.0.0"}}),
    ] {
        let (status, got) = post(router(f.state.clone()), "/v1/settings", &body).await;
        assert_eq!(
            (status, got["error"].as_str()),
            (StatusCode::BAD_REQUEST, Some("bad_request")),
            "{body}"
        );
    }
    assert_eq!(f.state.loopback().address().await, None);
}

fn req(
    method: Method,
    uri: &str,
    host: Option<&str>,
    content_type: Option<&str>,
    body: &str,
) -> Request<Body> {
    let mut r = Request::builder().method(method).uri(uri);
    if let Some(h) = host {
        r = r.header(header::HOST, h);
    }
    if let Some(c) = content_type {
        r = r.header(header::CONTENT_TYPE, c);
    }
    r.body(Body::from(body.to_owned())).unwrap()
}

// DNS rebinding: a Host other than 127.0.0.1:<port> or localhost:<port> is refused, on every path
#[tokio::test]
async fn the_guard_refuses_another_host() {
    let f = fixture();
    let api = guarded(router(f.state.clone()), 9);
    let app = || api.clone();
    for host in ["127.0.0.1:9", "localhost:9"] {
        assert_eq!(
            send(app(), req(Method::GET, "/v1/status", Some(host), None, ""))
                .await
                .0,
            StatusCode::OK,
            "{host}"
        );
    }
    for host in [
        Some("evil.example:9"),
        Some("127.0.0.1:10"),
        Some("localhost"),
        Some("127.0.0.1"),
        None,
    ] {
        for path in ["/v1/status", "/docs/", "/nowhere"] {
            let (status, _, body) = send(app(), req(Method::GET, path, host, None, "")).await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{host:?} {path}");
            assert_eq!(
                serde_json::from_slice::<Value>(&body).unwrap()["error"],
                "forbidden_host"
            );
        }
    }
}

// no form posts: a write must be Content-Type: application/json, behind the guard and in memory, on every POST
#[tokio::test]
async fn the_guard_refuses_a_post_that_is_not_json() {
    let f = fixture();
    let api = router(f.state.clone());
    let host = Some("127.0.0.1:9");
    for ct in [
        None,
        Some("application/x-www-form-urlencoded"),
        Some("text/plain"),
        Some("multipart/form-data"),
        Some("application/jsonp"),
    ] {
        let (status, _, body) = send(
            guarded(api.clone(), 9),
            req(Method::POST, "/v1/settings", host, ct, "a=b"),
        )
        .await;
        assert_eq!(status, StatusCode::UNSUPPORTED_MEDIA_TYPE, "{ct:?}");
        assert_eq!(
            serde_json::from_slice::<Value>(&body).unwrap()["error"],
            "unsupported_media_type"
        );
    }
    let change = r#"{"loopback": {"enabled": false}}"#;
    for ct in ["application/json", "application/json; charset=utf-8"] {
        let (status, _, _) = send(
            guarded(api.clone(), 9),
            req(Method::POST, "/v1/settings", host, Some(ct), change),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{ct}");
    }
    let spec = spec();
    let posts: Vec<&String> = spec["paths"]
        .as_object()
        .unwrap()
        .iter()
        .filter(|(_, ops)| ops.get("post").is_some())
        .map(|(p, _)| p)
        .collect();
    assert_eq!(posts.len(), 16);
    for path in posts {
        let (status, _, _) = send(
            api.clone(),
            req(Method::POST, path, None, Some("text/plain"), "{}"),
        )
        .await;
        assert_eq!(status, StatusCode::UNSUPPORTED_MEDIA_TYPE, "{path}");
    }
}

// the guard refuses a write that is not JSON itself, before any route: every POST route refuses one too, so a route
// that took no JSON body would be what the guard stands for
#[tokio::test]
async fn the_guard_refuses_a_form_post_before_any_route_sees_it() {
    let f = fixture();
    let api = router(f.state.clone());
    let form = |api| {
        send(
            api,
            req(
                Method::POST,
                "/v1/status",
                Some("127.0.0.1:9"),
                Some("text/plain"),
                "a=b",
            ),
        )
    };
    assert_eq!(
        form(api.clone()).await.0,
        StatusCode::METHOD_NOT_ALLOWED,
        "a route that takes no POST, unguarded"
    );
    assert_eq!(
        form(guarded(api, 9)).await.0,
        StatusCode::UNSUPPORTED_MEDIA_TYPE
    );
}

// no CORS: a browser's preflight and a cross-origin request get no access-control header
#[tokio::test]
async fn no_cors_header_is_ever_sent() {
    let f = fixture();
    for method in [Method::OPTIONS, Method::GET] {
        let mut r = req(method.clone(), "/v1/status", Some("127.0.0.1:9"), None, "");
        r.headers_mut()
            .insert(header::ORIGIN, "https://evil.example".parse().unwrap());
        r.headers_mut().insert(
            header::ACCESS_CONTROL_REQUEST_METHOD,
            "POST".parse().unwrap(),
        );
        let (_, headers, _) = send(guarded(router(f.state.clone()), 9), r).await;
        assert!(
            headers
                .keys()
                .all(|k| !k.as_str().starts_with("access-control-")),
            "{method}: {headers:?}"
        );
    }
}
