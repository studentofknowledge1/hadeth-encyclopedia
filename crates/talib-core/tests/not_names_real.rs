//! The common words that are no names (`not_names`), each found in the text of a real `content.db`
//! (TALIB_CONTENT_DB). Ignored by default:
//! `cargo test -p talib-core --release --test not_names_real -- --ignored --nocapture`.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, OpenFlags};
use talib_core::markup::{self, Element};
use talib_core::{
    content::register_text_function, markup_index, narrators, nodes, not_names, trees,
};

const INDEX_OF_MEN: i64 = 4;

fn db() -> Connection {
    let path = std::env::var("TALIB_CONTENT_DB").expect("TALIB_CONTENT_DB");
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    register_text_function(&conn).unwrap();
    conn
}

fn raw(conn: &Connection, node: i64) -> String {
    conn.query_row("SELECT t(content) FROM node WHERE id = ?1", [node], |r| {
        r.get(0)
    })
    .unwrap()
}

fn of(e: &Element, tag: &str, link: i64) -> bool {
    e.tag == tag && e.link() == Some(link.to_string().as_str())
}

#[test]
#[ignore = "needs a content.db"]
fn every_word_of_the_list_is_in_its_text_and_only_it_is_cleared() {
    let conn = db();
    let mut words: BTreeMap<i64, Vec<(&str, i64, &str)>> = BTreeMap::new();
    for (tag, link, word, node) in not_names::places() {
        words.entry(node).or_default().push((tag, link, word));
    }
    let mut cleared = 0;
    for (node, words) in words {
        let before = markup::parse(&raw(&conn, node)).unwrap();
        let given = nodes::node(&conn, node).unwrap().unwrap().content.unwrap();
        assert_eq!(
            Some(&given),
            nodes::texts_by_ids(&conn, &[node]).unwrap()[0]
                .content
                .as_ref()
        );
        let after = markup::parse(&given).unwrap();
        let text = |c: &str| {
            markup::parse(&format!("<a>{c}</a>")).unwrap()[0]
                .text
                .clone()
        };
        assert_eq!(
            text(&raw(&conn, node)),
            text(&given),
            "{node}: the same words"
        );
        for (tag, link, word) in words {
            let is_it = |e: &&Element| {
                of(e, tag, link) && e.text.trim_matches(|c: char| !c.is_alphabetic()) == word
            };
            assert!(before.iter().any(|e| is_it(&e)), "{node}: {word}");
            assert!(!after.iter().any(|e| is_it(&e)), "{node}: {word}");
            // the lists of the man's places say what the text now says
            let named = after.iter().any(|e| of(e, tag, link));
            let listed = markup_index::nodes(&conn, tag, false, link).unwrap();
            assert_eq!(listed.contains(&node), named, "{node}: {word}");
        }
        cleared += before.len() - after.len();
    }
    assert_eq!(cleared, 112);
}

#[test]
#[ignore = "needs a content.db"]
fn an_entry_of_the_index_of_men_with_no_place_left_is_out_of_it_and_no_other() {
    let conn = db();
    let shown: BTreeSet<i64> = trees::index_items(&conn, INDEX_OF_MEN)
        .unwrap()
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    let men: BTreeSet<i64> = not_names::places()
        .filter(|p| p.0 == "علم_رجل")
        .map(|p| p.1)
        .collect();
    for man in men {
        let entry: bool = conn
            .query_row(
                "SELECT EXISTS (SELECT 1 FROM index_item WHERE id = ?1 AND index_id = ?2)",
                [man, INDEX_OF_MEN],
                |r| r.get(0),
            )
            .unwrap();
        let named = !markup_index::nodes(&conn, "علم_رجل", false, man)
            .unwrap()
            .is_empty();
        assert_eq!(shown.contains(&man), entry && named, "{man}");
    }
}

#[test]
#[ignore = "needs a content.db"]
fn the_branch_of_faith_is_no_place_of_shuba_and_no_occurrence_of_his_name() {
    let conn = db();
    let m = narrators::mentions(&conn, 2779).unwrap();
    assert!(
        m.mentioned
            .iter()
            .chain(&m.others)
            .all(|n| n.node_id != 11703)
    );
    let form = narrators::name_forms_summed(&conn, 2779)
        .unwrap()
        .into_iter()
        .find(|f| f.text.as_deref() == Some("شعبة"))
        .unwrap();
    assert_eq!(form.frequency, 16_796, "16,797 in the data");
    assert!(
        !narrators::form_hadiths(&conn, 2779, form.form_text_id)
            .unwrap()
            .contains(&11703)
    );
}
