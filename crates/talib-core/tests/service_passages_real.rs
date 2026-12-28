//! The service texts of a hadith (الشروح، أسباب الورود، الطب النبوي، الأمثال، الإدراج، المتواتر، السيرة، الربط
//! بالمخالف) cited as references on the real `content.db` (TALIB_CONTENT_DB): each with its book, part and page, and
//! the passage the data names (`hadith_service.reserve`) an element of its text, always a `<متن>` and the only element
//! with that link, so the viewer marks it (PieceText marks a matn when no saying carries the link).
//! Ignored by default: `cargo test -p talib-core --release --test service_passages_real -- --ignored --nocapture`.

use std::collections::BTreeMap;
use std::path::Path;

use talib_core::services::service_texts;

fn open() -> rusqlite::Connection {
    let path = std::env::var("TALIB_CONTENT_DB").expect("TALIB_CONTENT_DB");
    talib_core::content::ContentDb::open(Path::new(&path))
        .unwrap()
        .into_connection()
}

/// The service types the panel reads from `hadith_service` (ServicesPanel.vue's TYPES).
const TYPES: [i64; 12] = [1, 2, 3, 4, 5, 6, 7, 11, 12, 13, 14, 17];

/// Sahih al-Bukhari 3 (node 7, the beginning of revelation) has «السيرة» in Ibn Hisham's السيرة النبوية 1/234 (node
/// 814221), the passage its matn.
#[test]
#[ignore = "needs a content.db"]
fn a_biography_text_is_cited_and_names_its_passage() {
    let conn = open();
    let texts = service_texts(&conn, 7, &[17]).unwrap();
    let t = texts.iter().find(|t| t.id == 814221).expect("node 814221");
    assert_eq!(
        (t.book_title.as_deref(), t.part, t.page),
        (Some("السيرة النبوية"), Some(1), Some(234))
    );
    assert_eq!(t.links, [81002621]);
    assert!(
        t.content
            .as_deref()
            .unwrap_or("")
            .contains("<متن ربط=\"81002621\"")
    );
}

/// Every passage the data names is one `<متن>` of its text, no other element carrying its link; every text has its
/// book, part and page.
#[test]
#[ignore = "needs a content.db"]
fn every_service_passage_is_a_matn_of_its_text() {
    let conn = open();
    let marks = vec!["?"; TYPES.len()].join(",");
    let rows: Vec<(i64, i64, Option<i64>)> = conn
        .prepare(&format!(
            "SELECT service_node_id, type_id, nullif(reserve, 0) FROM hadith_service WHERE type_id IN ({marks})
             ORDER BY service_node_id"
        ))
        .unwrap()
        .query_map(rusqlite::params_from_iter(TYPES), |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?))
        })
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let unplaced: i64 = conn
        .query_row(
            &format!(
                "SELECT count(*) FROM hadith_service s JOIN node n ON n.id = s.service_node_id
                 WHERE s.type_id IN ({marks}) AND (n.part_num IS NULL OR n.page_num IS NULL)"
            ),
            rusqlite::params_from_iter(TYPES),
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(unplaced, 0, "a service text without its part or page");
    let mut node = -1;
    let mut tags_of: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut by_tag: BTreeMap<String, usize> = BTreeMap::new();
    let mut missing: BTreeMap<i64, usize> = BTreeMap::new();
    let mut with_passage = 0;
    for (n, ty, link) in &rows {
        let Some(link) = link else { continue };
        with_passage += 1;
        if *n != node {
            node = *n;
            let content: Option<String> = conn
                .query_row("SELECT t(content) FROM node WHERE id = ?1", [node], |x| {
                    x.get(0)
                })
                .unwrap();
            tags_of.clear();
            for e in talib_core::markup::parse(content.as_deref().unwrap_or("")).unwrap_or_default()
            {
                if let Some(l) = e.link() {
                    tags_of
                        .entry(l.trim().to_owned())
                        .or_default()
                        .push(e.tag.clone());
                }
            }
        }
        match tags_of.get(&link.to_string()) {
            None => *missing.entry(*ty).or_default() += 1,
            Some(tags) => *by_tag.entry(tags.join("+")).or_default() += 1,
        }
    }
    println!(
        "{} rows, {with_passage} naming a passage: by its elements' tags {by_tag:?}; not in the text, by type {missing:?}",
        rows.len()
    );
    assert_eq!(
        by_tag.keys().collect::<Vec<_>>(),
        ["متن"],
        "a passage is one matn"
    );
    // 561 of «الربط بالمخالف» (type 11) name a link their text does not have: the text opens, nothing is marked
    assert!(
        missing.keys().all(|t| *t == 11) && missing.values().sum::<usize>() <= 561,
        "{missing:?}"
    );
}
