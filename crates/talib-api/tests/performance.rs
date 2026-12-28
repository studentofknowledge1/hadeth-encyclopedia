//! Performance through the API: opening a hadith with its book and services, the requests the viewer makes, through
//! the router (p95 ≤ 30 ms), and the routes with their heaviest arguments (each ≤ 100 ms), over the real
//! `content.db`.
//!
//!   TALIB_CONTENT_DB=... cargo test --release -p talib-api --test performance -- --ignored --nocapture
//! `TALIB_PERF_FACTOR` scales the limits (3 for a slow machine).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::PathBuf;
use std::time::Instant;

use axum::Router;
use axum::body::Body;
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::Value;
use talib_api::{AppState, Config, ContentSource, router};
use talib_core::content::ContentDb;
use tower::ServiceExt;

fn factor() -> f64 {
    std::env::var("TALIB_PERF_FACTOR")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1.0)
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    let i = ((sorted.len() as f64 * p).ceil() as usize).clamp(1, sorted.len()) - 1;
    sorted[i]
}

/// A GET through the router; it must answer 200.
async fn get(app: &Router, uri: &str) -> Value {
    let res = app
        .clone()
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(
        status,
        StatusCode::OK,
        "{uri}: {}",
        String::from_utf8_lossy(&body)
    );
    serde_json::from_slice(&body).unwrap()
}

#[tokio::test]
#[ignore = "needs content.db (TALIB_CONTENT_DB)"]
async fn opening_a_hadith_with_its_services_is_fast() {
    let path = PathBuf::from(std::env::var("TALIB_CONTENT_DB").expect("TALIB_CONTENT_DB"));
    // the sample, read beside the API: 400 hadith with at least one service, spread over the whole table, and every
    // kind of service
    let (ids, kinds) = {
        let conn = ContentDb::open(&path).unwrap().into_connection();
        let mut stmt = conn
            .prepare("SELECT id FROM node WHERE services_mask IS NOT NULL AND services_mask <> 0 ORDER BY id")
            .unwrap();
        let all: Vec<i64> = stmt
            .query_map([], |r| r.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        let step = (all.len() / 400).max(1);
        let ids: Vec<i64> = all.into_iter().step_by(step).take(400).collect();
        let mut stmt = conn
            .prepare("SELECT DISTINCT type_id FROM hadith_service ORDER BY type_id")
            .unwrap();
        let kinds = stmt
            .query_map([], |r| r.get::<_, i64>(0))
            .unwrap()
            .map(|t| t.unwrap().to_string())
            .collect::<Vec<_>>()
            .join(",");
        (ids, kinds)
    };
    assert!(ids.len() >= 100, "too few hadith with services");
    let dir = tempfile::TempDir::new().unwrap();
    let app = router(AppState::open(Config {
        content: ContentSource::Given {
            db: path,
            index: None,
        },
        user_db: dir.path().join("user.db"),
    }));
    // warm the file cache once: the target is for a program that is already running
    for id in ids.iter().take(20) {
        get(&app, &format!("/v1/nodes/{id}")).await;
    }
    // the requests the viewer makes to open a hadith from another book (BookViewer.vue, ServicesPanel.vue): the node,
    // its book (record, summary, editions, the contents' roots), its place (ancestors, the headings beside it), its
    // services
    let mut ms = Vec::new();
    for id in &ids {
        let t0 = Instant::now();
        let node = get(&app, &format!("/v1/nodes/{id}")).await;
        let (book, parent) = (&node["book_id"], &node["parent_id"]);
        for uri in [
            format!("/v1/books/{book}"),
            format!("/v1/books/{book}/summary"),
            format!("/v1/books/{book}/editions"),
            format!("/v1/books/{book}/nodes/0/children"),
            format!("/v1/nodes/{id}/ancestors"),
            format!("/v1/books/{book}/nodes/{parent}/headings"),
            format!("/v1/hadith/{id}/services"),
            format!("/v1/nodes/{id}/subjects"),
            format!("/v1/hadith/{id}/service-texts?types={kinds}"),
        ] {
            get(&app, &uri).await;
        }
        ms.push(t0.elapsed().as_secs_f64() * 1000.0);
    }
    ms.sort_by(f64::total_cmp);
    let (p50, p95, max) = (
        percentile(&ms, 0.5),
        percentile(&ms, 0.95),
        ms[ms.len() - 1],
    );
    println!(
        "open a hadith with its book and services: {} runs, p50 {p50:.2} ms, p95 {p95:.2} ms, max {max:.2} ms",
        ms.len()
    );
    assert!(p95 <= 30.0 * factor(), "p95 {p95:.2} ms over the target");
}

/// The routes with their heaviest arguments in the real data: the whole lists, the largest
/// narrator, chain tree, contents level and scholar. The root subject's 260,305 hits are left out: about 180 ms, once
/// per pick, and not paged by decision (the report's "Decisions").
const HEAVIEST: &[&str] = &[
    "/v1/critics/scholars",
    "/v1/critics",
    "/v1/critics/scholars/484/sayings",
    // the critic with the most sayings (ابن حبان, 18,005)
    "/v1/critics/scholars/12426/sayings",
    // a page of the verdicts of the scholar with the most rows (الدارقطني, 39,006) and of the one with the most
    // judgments (الهيثمي, 16,015): the first, al-Daraqutni's last, and his filtered by the words that find the most
    // («صحيح», 11,660) and by Abu Dawud 1's («والصحيح حديث المغيرة», 33)
    "/v1/judgments/scholars/12982/verdicts",
    "/v1/judgments/scholars/12982/verdicts?offset=38986",
    "/v1/judgments/scholars/12982/verdicts?filter=%D8%B5%D8%AD%D9%8A%D8%AD",
    "/v1/judgments/scholars/12982/verdicts?filter=%D9%88%D8%A7%D9%84%D8%B5%D8%AD%D9%8A%D8%AD%20%D8%AD%D8%AF%D9%8A%D8%AB%20%D8%A7%D9%84%D9%85%D8%BA%D9%8A%D8%B1%D8%A9&offset=20",
    "/v1/judgments/scholars/21589/verdicts",
    // the hadith with the most judgments (53), by scholar with their references, and one judgment with its own
    "/v1/hadith/108672/judgments/by-scholar",
    "/v1/judgments/480389",
    // the line of soundness of the hadith with the most judgments
    "/v1/hadith/soundness?ids=108672",
    // the hadith the takhreej and ilal books speak of most (34 rows), with the passages
    "/v1/hadith/16786/takhreej-books",
    // the hadith with the most witnesses (1,937), by the man each is from; the longest merged texts (775 and 648
    // additions, with 4,047 and 3,025 sources)
    "/v1/hadith/127736/witnesses",
    "/v1/hadith/15048/witnesses",
    // a page of «التخريج» with the chapters of its narrations: the 50 hadiths deepest under their headings
    "/v1/nodes/chapters?ids=309985,309986,309987,309988,309989,309990,309991,309992,309993,309994,309995,309996,309997,309998,309999,310000,310002,310003,310004,310005,310006,310007,310008,310009,310010,310011,310012,310013,310014,310015,310016,310017,310018,310019,310020,310021,310022,310023,310024,310025,310026,310027,310028,310029,310030,310031,310032,310033,319880,319882",
    // the most commentaries of a hadith's «الشرح» (186), and those of the largest takhreej (1,020 narrations)
    "/v1/hadith/15086/commentaries",
    "/v1/hadith/130396/commentaries",
    "/v1/compound-matns/20040",
    "/v1/compound-matns/21465",
    "/v1/books/8/compare?with=1,2,3,4,5,6&show=agreed",
    "/v1/books/8/compare?with=1,2,3,4,5,6&show=additions",
    // the pages of «متفق» (20 hadiths) with the most counterparts: of سنن الدارقطني in the six books (2,235), and of
    // المعجم الكبير in سنن البيهقي (1,710); and the first of البخاري in مسلم
    "/v1/hadith/counterparts?books=1,2,3,4,5,6&ids=147981,147982,147983,147984,148001,148002,148003,148004,148005,148006,148007,148008,148009,148017,148018,148019,148029,148084,148086,148087",
    "/v1/hadith/counterparts?books=17&ids=308384,308385,308386,308388,308389,308391,308392,308393,308394,308395,308396,308397,308398,308399,308400,308401,308402,308403,308404,308405",
    "/v1/hadith/counterparts?books=2&ids=5,6,7,8,10,14,15,16,17,18,20,21,23,24,25,26,28,29,30,31",
    // the search inside the sections of المعاجم والفهارس: the chains (797,473 items) by one letter, which most have, and
    // by the narrator most of them have (their names are read once, at the first), the topics, and the compound texts
    // (16,525) by a word nearly all have
    "/v1/trees/asaned/search?q=%D8%A7",
    "/v1/trees/asaned/search?q=%D8%A7%D9%84%D8%A8%D9%8A%D9%87%D9%82%D9%8A&offset=30000",
    "/v1/trees/subject/search?q=%D8%A7",
    "/v1/hadith/compound?q=%D9%82%D8%A7%D9%84",
    // the hadith with the largest takhreej (703 narrations): the tree of its texts, their references and its chains
    "/v1/hadith/148001/takhreej",
    "/v1/hadith/148001/chain-tree?scope=takhreej",
    "/v1/hadith/2554/chain-tree?scope=takhreej",
    "/v1/books/8/nodes/157546/children",
    "/v1/books/8/nodes/157546/headings",
    "/v1/views/RwahAbsName?limit=100000",
    "/v1/views/RawiShyoukhSP?p1=13901&limit=2000",
    "/v1/views/RawiTalamizSP?p1=4677&limit=2000",
    "/v1/narrators/3447/teachers/6279/hadiths",
    // the forms of transmission of the largest link (10,846 hadiths) and of al-A'mash's from his biggest teacher (2,020)
    "/v1/narrators/3447/teachers/6279/hadiths/forms",
    "/v1/narrators/2638/teachers/128/hadiths/forms",
    "/v1/narrators/3447/books/16/hadiths",
    "/v1/narrators/3320",
    "/v1/narrators/3320/books",
    "/v1/narrators/3320/books/16/hadiths",
    // the mentions read the texts: of أبو هريرة، عمر، شعبة، الزهري, and of the two with the most of them, narrators of
    // the books' own chains (16285: 1,658 texts, 3447: 1,222)
    "/v1/narrators/3320/mentions",
    "/v1/narrators/4677/mentions",
    "/v1/narrators/2779/mentions",
    "/v1/narrators/5917/mentions",
    "/v1/narrators/16285/mentions",
    "/v1/narrators/3447/mentions",
    // the narrator with the most sayings (271), by critic with their references
    "/v1/narrators/1389/sayings/by-critic",
    // the narrator with the most classified sayings (161), by type with their critics and references
    "/v1/narrators/1389/relations/by-type",
    // the narrator in the most classifications with others (531, either way), and the pair with the most rows (52:
    // عطاء بن السائب and سفيان الثوري, «الاختلاط» among them)
    "/v1/narrators/15104/relations/pairs",
    "/v1/narrators/4389/relations/with/2472",
    // the narrator with the longest biography entries (484, 12 entries, the most text) and one with the most (3081, 18)
    "/v1/narrators/484/biography/entries",
    "/v1/narrators/3081/biography/entries",
    // the narrator with the most name-form rows (550), summed by form
    "/v1/narrators/22587/name-forms/summed",
    // al-A'mash's biggest form, «الأعمش» (10,446 hadiths), and the form whose lookup is the slowest (3320's, 18113)
    "/v1/narrators/2638/name-forms/14251/hadiths",
    "/v1/narrators/3320/name-forms/18113/hadiths",
    "/v1/indexes/4/items",
    "/v1/jarh-terms/1/narrators",
    "/v1/matn-comparisons/208185",
    "/v1/subjects/2/hits",
    // the largest main topic, الفقه: what its card says
    "/v1/subjects/8333/count",
];

#[tokio::test]
#[ignore = "needs content.db (TALIB_CONTENT_DB)"]
async fn every_route_answers_its_heaviest_arguments_within_100_ms() {
    let path = PathBuf::from(std::env::var("TALIB_CONTENT_DB").expect("TALIB_CONTENT_DB"));
    // the teachers of the narrator with the most (1,494): the grades the narrator screen asks for them at once
    let teachers = {
        let conn = ContentDb::open(&path).unwrap().into_connection();
        conn.query_row(
            "SELECT group_concat(teacher_id) FROM narrator_teacher WHERE student_id = 13901",
            [],
            |r| r.get::<_, String>(0),
        )
        .unwrap()
    };
    let dir = tempfile::TempDir::new().unwrap();
    let app = router(AppState::open(Config {
        content: ContentSource::Given {
            db: path,
            index: None,
        },
        user_db: dir.path().join("user.db"),
    }));
    let grades = format!("/v1/narrators/grades?ids={teachers}");
    let mut over = Vec::new();
    // every narrator with all he is found by (7 MB, about 65 ms, and as long to read it here): once a session, while the
    // screen says it is loading; what is typed is then found in it without a call
    let once = "/v1/narrators";
    for uri in HEAVIEST.iter().copied().chain([grades.as_str(), once]) {
        let limit = if uri == once { 200.0 } else { 100.0 };
        let mut best = f64::INFINITY;
        for _ in 0..3 {
            let t0 = Instant::now();
            get(&app, uri).await;
            best = best.min(t0.elapsed().as_secs_f64() * 1000.0);
        }
        println!("{best:8.2} ms  {}", &uri[..uri.len().min(80)]);
        if best > limit * factor() {
            over.push(format!("{uri}: {best:.1} ms"));
        }
    }
    assert!(over.is_empty(), "over 100 ms: {over:?}");
}

/// The pages of the scholars' screen with their references (the reference is paramount), each read
/// within 50 ms: a page of the verdicts of the scholar with the most (الهيثمي, 16,015) and of the sayings of the
/// critic with the most (ابن حبان, 18,005), 20 a page, their first and their last; the sayings of the first 50
/// narrators of «ثقة», the term said of the most (5,157); the sayings with references of the scholar with the most on a
/// topic of the hadith sciences.
#[tokio::test]
#[ignore = "needs content.db (TALIB_CONTENT_DB)"]
async fn the_scholars_screens_pages_with_their_references_are_read_within_50_ms() {
    let path = PathBuf::from(std::env::var("TALIB_CONTENT_DB").expect("TALIB_CONTENT_DB"));
    let uris: Vec<String> = {
        let conn = ContentDb::open(&path).unwrap().into_connection();
        let column = |sql: &str| -> Vec<i64> {
            conn.prepare(sql)
                .unwrap()
                .query_map([], |r| r.get(0))
                .unwrap()
                .map(Result::unwrap)
                .collect()
        };
        let join = |ids: &[i64]| ids.iter().map(i64::to_string).collect::<Vec<_>>().join(",");
        let judgments = column(
            "SELECT j.id FROM judgment j JOIN judgment_hadith h ON h.judgment_id = j.id WHERE j.scholar_id = 21589
             ORDER BY h.hadith_id, j.id",
        );
        let said = column(
            "SELECT DISTINCT s.id FROM critic c JOIN critic_say_critic sc ON sc.critic_id = c.id
             JOIN critic_say s ON s.id = sc.say_id WHERE c.scholar_id = 12426 ORDER BY s.narrator_id, s.sort, s.id",
        );
        let thiqa = column(
            "SELECT say_id FROM narrator_jarh WHERE term_id = 1 AND narrator_id IN
               (SELECT DISTINCT narrator_id FROM narrator_jarh WHERE term_id = 1 ORDER BY narrator_id LIMIT 50)",
        );
        let topic: (i64, i64) = conn
            .query_row(
                "SELECT topic_node_id, scholar_id FROM expression_saying GROUP BY 1, 2 ORDER BY count(*) DESC LIMIT 1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert!(judgments.len() > 16_000 && said.len() > 18_000 && thiqa.len() > 50);
        vec![
            format!("/v1/judgments?ids={}", join(&judgments[..20])),
            format!(
                "/v1/judgments?ids={}",
                join(&judgments[judgments.len() - 20..])
            ),
            format!("/v1/sayings?ids={}", join(&said[..20])),
            format!("/v1/sayings?ids={}", join(&said[said.len() - 20..])),
            format!("/v1/sayings?ids={}", join(&thiqa)),
            format!("/v1/topics/{}/sayings?scholar={}", topic.0, topic.1),
        ]
    };
    let dir = tempfile::TempDir::new().unwrap();
    let app = router(AppState::open(Config {
        content: ContentSource::Given {
            db: path,
            index: None,
        },
        user_db: dir.path().join("user.db"),
    }));
    let mut over = Vec::new();
    for uri in &uris {
        let mut best = f64::INFINITY;
        let mut answer = Value::Null;
        for _ in 0..3 {
            let t0 = Instant::now();
            answer = get(&app, uri).await;
            best = best.min(t0.elapsed().as_secs_f64() * 1000.0);
        }
        let rows = answer.as_array().unwrap();
        assert!(!rows.is_empty(), "{uri}");
        assert!(
            rows.iter()
                .all(|r| !r["refs"].as_array().unwrap().is_empty()),
            "{uri}: a row with no reference"
        );
        println!(
            "{best:8.2} ms  {} rows  {}",
            rows.len(),
            &uri[..uri.len().min(80)]
        );
        if best > 50.0 * factor() {
            over.push(format!("{uri}: {best:.1} ms"));
        }
    }
    assert!(over.is_empty(), "over 50 ms: {over:?}");
}
