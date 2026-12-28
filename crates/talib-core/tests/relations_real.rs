//! A narrator's classifications («تصنيفات خاصة») on the real `content.db` (TALIB_CONTENT_DB):
//! the types of al-A'mash and Adam in the types' order, the sayings of each type each once, and no second
//! narrator where the data has none; the classifications
//! between two narrators (on a teacher's or a student's row), both ways.
//! Ignored by default: `cargo test -p talib-core --release --test relations_real -- --ignored --nocapture`.

use std::collections::BTreeSet;
use std::path::Path;

use talib_core::relations::{Classification, between, classifications, pairs};

fn open() -> rusqlite::Connection {
    let path = std::env::var("TALIB_CONTENT_DB").expect("TALIB_CONTENT_DB");
    talib_core::content::ContentDb::open(Path::new(&path))
        .unwrap()
        .into_connection()
}

/// The sayings of a classification, each once whatever critics they are under.
fn sayings(c: &Classification) -> Vec<i64> {
    c.groups
        .iter()
        .flat_map(|g| g.sayings.iter().flat_map(|s| s.say_ids.iter().copied()))
        .collect()
}

#[test]
#[ignore = "needs a content.db"]
fn al_amashs_types_come_in_order_each_with_its_sayings() {
    let conn = open();
    let classes = classifications(&conn, 2638, None).unwrap();
    let seen: Vec<(&str, usize)> = classes
        .iter()
        .map(|c| (c.name.as_deref().unwrap(), sayings(c).len()))
        .collect();
    // the types, in their order, and the sayings of each
    assert_eq!(
        seen,
        [
            ("الإرسال", 42),
            ("الإدراك", 19),
            ("التدليس", 9),
            ("إثبات سماع الراوي", 5),
            ("الاختلاف في سماع الراوي", 1),
            ("التضعيف الاستثنائي", 1),
            ("المفاضلة بين الرواة", 4),
            ("المفاضلة بين الرواة في بلد", 1),
        ]
    );
    // Anas is named beside his sayings of «الإرسال», on the upper side
    let irsal = &classes[0];
    assert!(
        irsal
            .narrators
            .iter()
            .any(|n| n.narrator_id == 822 && n.name == "أنس بن مالك" && n.is_teacher),
        "{:?}",
        irsal.narrators
    );
    // the one saying of «المفاضلة بين الرواة في بلد» names nobody (second 0)
    assert!(classes[7].narrators.is_empty());
}

#[test]
#[ignore = "needs a content.db"]
fn adam_has_one_type() {
    let conn = open();
    let classes = classifications(&conn, 3, None).unwrap();
    let names: Vec<_> = classes.iter().map(|c| c.name.as_deref().unwrap()).collect();
    assert_eq!(names, ["إثبات سماع الراوي"]);
    assert_eq!(sayings(&classes[0]).len(), 2);
}

#[test]
#[ignore = "needs a content.db"]
fn every_narrators_sayings_come_once_a_type_and_nobody_unknown_is_named() {
    let conn = open();
    let firsts: Vec<i64> = conn
        .prepare("SELECT DISTINCT first_id FROM narrator_relation ORDER BY 1")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(firsts.len(), 5004);
    let (mut rows, mut named, mut types) = (0usize, 0usize, 0usize);
    for first in firsts {
        for c in classifications(&conn, first, None).unwrap() {
            types += 1;
            let says = sayings(&c);
            let distinct: BTreeSet<i64> = says.iter().copied().collect();
            assert_eq!(
                says.len(),
                distinct.len(),
                "narrator {first}, type {}",
                c.type_id
            );
            let expected: BTreeSet<i64> = conn
                .prepare(
                    "SELECT say_id FROM narrator_relation WHERE first_id = ?1 AND type_id = ?2",
                )
                .unwrap()
                .query_map([first, c.type_id], |r| r.get(0))
                .unwrap()
                .collect::<Result<_, _>>()
                .unwrap();
            assert_eq!(distinct, expected, "narrator {first}, type {}", c.type_id);
            rows += says.len();
            for n in &c.narrators {
                assert!(
                    n.narrator_id != 0 && n.narrator_id != first,
                    "narrator {first}: {n:?}"
                );
                assert!(!n.name.contains("لم نهتد"), "narrator {first}: {n:?}");
                assert!(distinct.contains(&n.say_id));
            }
            named += c.narrators.len();
        }
    }
    println!("{types} types, {rows} sayings, {named} second narrators named");
}

#[test]
#[ignore = "needs a content.db"]
fn al_amash_and_anas_have_four_types() {
    let conn = open();
    // al-A'mash's row for Anas
    let four = ["الإرسال", "الإدراك", "التدليس", "إثبات سماع الراوي"];
    let anas = pairs(&conn, 2638)
        .unwrap()
        .into_iter()
        .find(|p| p.narrator_id == 822)
        .unwrap();
    let names: Vec<_> = anas
        .types
        .iter()
        .map(|t| t.name.as_deref().unwrap())
        .collect();
    assert_eq!(names, four);
    // the sayings of each, from al-A'mash's rows naming Anas (none the other way)
    let both = between(&conn, 2638, 822).unwrap();
    let seen: Vec<_> = both
        .as_first
        .iter()
        .map(|c| (c.name.as_deref().unwrap(), sayings(c).len()))
        .collect();
    assert_eq!(
        seen,
        [
            ("الإرسال", 18),
            ("الإدراك", 5),
            ("التدليس", 2),
            ("إثبات سماع الراوي", 2)
        ]
    );
    assert!(both.as_second.is_empty());
    // from Anas's side the pair is the same, its sayings al-A'mash's
    let from_anas = pairs(&conn, 822)
        .unwrap()
        .into_iter()
        .find(|p| p.narrator_id == 2638)
        .unwrap();
    assert_eq!(from_anas.types, anas.types);
    let swapped = between(&conn, 822, 2638).unwrap();
    assert_eq!(
        (swapped.as_first, swapped.as_second),
        (both.as_second, both.as_first)
    );
}

#[test]
#[ignore = "needs a content.db"]
fn every_pair_is_the_rows_of_both_ways_and_reads_their_sayings() {
    let conn = open();
    let narrators: Vec<i64> = conn
        .prepare(
            "SELECT first_id FROM narrator_relation UNION SELECT second_id FROM narrator_relation ORDER BY 1",
        )
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    let (mut pair_count, mut checked) = (0usize, 0usize);
    for id in narrators {
        for p in pairs(&conn, id).unwrap() {
            pair_count += 1;
            assert!(p.narrator_id != 0 && p.narrator_id != id, "{id}: {p:?}");
            let types: Vec<i64> = p.types.iter().map(|t| t.type_id).collect();
            let expected: Vec<i64> = conn
                .prepare(
                    "SELECT DISTINCT r.type_id FROM narrator_relation r JOIN narrator_relation_type t ON t.id = r.type_id
                     WHERE (r.first_id = ?1 AND r.second_id = ?2) OR (r.first_id = ?2 AND r.second_id = ?1)
                     ORDER BY t.sibling_ord",
                )
                .unwrap()
                .query_map([id, p.narrator_id], |r| r.get(0))
                .unwrap()
                .collect::<Result<_, _>>()
                .unwrap();
            assert_eq!(types, expected, "{id} with {}", p.narrator_id);
            // the pairs of one way are read once, from the side of the first narrator
            if id < p.narrator_id {
                let both = between(&conn, id, p.narrator_id).unwrap();
                let mut read: Vec<i64> = both
                    .as_first
                    .iter()
                    .chain(&both.as_second)
                    .map(|c| c.type_id)
                    .collect();
                read.sort_unstable();
                read.dedup();
                let mut want = types.clone();
                want.sort_unstable();
                assert_eq!(read, want, "{id} with {}", p.narrator_id);
                // every row's saying is read under its type
                for c in both.as_first.iter().chain(&both.as_second) {
                    assert!(
                        !sayings(c).is_empty(),
                        "{id} with {}: {}",
                        p.narrator_id,
                        c.type_id
                    );
                }
                checked += 1;
            }
        }
    }
    println!("{pair_count} pairs seen from both sides, {checked} read");
}
