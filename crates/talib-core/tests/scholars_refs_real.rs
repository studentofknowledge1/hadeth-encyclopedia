//! The references of the scholars' screen («أقوال العلماء» of the sidebar), on the real `content.db`
//! (TALIB_CONTENT_DB): a scholar's verdict, his saying on a narrator and his saying on a topic of the hadith sciences
//! each cite where it is said (book, part and page, the passage).
//! Ignored by default: `cargo test -p talib-core --release --test scholars_refs_real -- --ignored --nocapture`.

use std::collections::BTreeMap;
use std::path::Path;

use talib_core::criticism::{SayRef, sayings_by_id};
use talib_core::critics::sayings_of_scholar;
use talib_core::expressions::{sayings, topics_of_scholar};
use talib_core::filter::Needle;
use talib_core::judgments::{judgments_by_id, verdicts_of_scholar};

/// The tags the viewer marks as a saying's passage (PieceText's PASSAGE_TAGS).
const MARKED_TAGS: [&str; 5] = ["نقد", "قول", "رتبة", "نقد_الراوي", "قول_عالم"];

fn open() -> rusqlite::Connection {
    let path = std::env::var("TALIB_CONTENT_DB").expect("TALIB_CONTENT_DB");
    talib_core::content::ContentDb::open(Path::new(&path))
        .unwrap()
        .into_connection()
}

/// A reference as cited: (node, book's title, part, page, hadith's number, links).
type Cited<'a> = (
    i64,
    Option<&'a str>,
    Option<i64>,
    Option<i64>,
    Option<&'a str>,
    &'a [i64],
);

/// A reference as [`Cited`].
fn cited(r: &SayRef) -> Cited<'_> {
    (
        r.node_id,
        r.book_title.as_deref(),
        r.part,
        r.page,
        r.hadith_number.as_deref(),
        &r.link_ids,
    )
}

/// The tags of the elements of a node's text that carry a link.
fn tags_of(conn: &rusqlite::Connection, node: i64) -> BTreeMap<String, Vec<String>> {
    let content: Option<String> = conn
        .query_row("SELECT t(content) FROM node WHERE id = ?1", [node], |x| {
            x.get(0)
        })
        .unwrap();
    let mut tags: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for e in talib_core::markup::parse(content.as_deref().unwrap_or("")).unwrap_or_default() {
        if let Some(l) = e.link() {
            tags.entry(l.trim().to_owned())
                .or_default()
                .push(e.tag.clone());
        }
    }
    tags
}

/// Al-Daraqutni's verdict on Abu Dawud 1 (judgment 480389) is in his list filtered by its words, and the page read of
/// it cites «العلل الواردة» 7/111 at node 755060 with its passage 75012442, as «الحكم على الحديث» does.
#[test]
#[ignore = "needs a content.db"]
fn al_daraqutnis_verdict_on_abu_dawud_1_cites_al_ilal_7_111() {
    let conn = open();
    let list =
        verdicts_of_scholar(&conn, 12982, &Needle::new("والصحيح حديث المغيرة"), 0, 1000).unwrap();
    let row = list
        .verdicts
        .iter()
        .find(|(hadith, _, _)| *hadith == 89054)
        .expect("Abu Dawud 1 in al-Daraqutni's verdicts");
    assert_eq!(row.1, 480389);
    assert_eq!(row.2.as_deref(), Some("والصحيح حديث المغيرة"));
    // the page: in the order asked, an id twice once, one with no judgment left out
    let page = judgments_by_id(&conn, &[480389, 0, 187, 480389]).unwrap();
    assert_eq!(page.iter().map(|j| j.id).collect::<Vec<_>>(), [480389, 187]);
    let j = &page[0];
    assert_eq!(j.scholar_name.as_deref(), Some("الدارقطني"));
    assert_eq!(j.refs.len(), 1);
    assert_eq!(
        cited(&j.refs[0]),
        (
            755060,
            Some("العلل الواردة في الأحاديث النبوية"),
            Some(7),
            Some(111),
            None,
            &[75012442][..]
        )
    );
    assert_eq!(page[1].refs[0].hadith_number.as_deref(), Some("3185"));
}

/// Every verdict of the scholar with the most (الهيثمي, 16,015) has its reference: a page of them read by id.
#[test]
#[ignore = "needs a content.db"]
fn every_verdict_of_the_most_judging_scholar_has_its_reference() {
    let conn = open();
    let list = verdicts_of_scholar(&conn, 21589, &Needle::default(), 0, usize::MAX).unwrap();
    assert!(list.total > 16_000, "{}", list.total);
    assert_eq!(list.verdicts.len(), list.total);
    let ids: Vec<i64> = list.verdicts.iter().map(|(_, j, _)| *j).collect();
    for page in ids.chunks(500) {
        for j in judgments_by_id(&conn, page).unwrap() {
            assert_eq!(j.refs.len(), 1, "{}", j.id);
            let r = &j.refs[0];
            assert!(
                r.book_title.is_some() && r.part.is_some() && r.page.is_some(),
                "{}",
                j.id
            );
        }
    }
}

/// A saying on a narrator, read by id as the scholars' screen reads a page of them, cites where it is quoted: عيسى بن
/// يونس's saying 54125 in «تهذيب الكمال» 20/195 (node 450702, passage 480480814); and every saying of the critic with
/// the most (ابن حبان, scholar 12426) has its reference.
#[test]
#[ignore = "needs a content.db"]
fn a_critics_saying_cites_where_it_is_quoted() {
    let conn = open();
    let rows = sayings_by_id(&conn, &[54125]).unwrap();
    assert!(!rows.is_empty());
    for row in &rows {
        assert_eq!(row.refs.len(), 1);
        assert_eq!(
            cited(&row.refs[0]),
            (
                450702,
                Some("تهذيب الكمال"),
                Some(20),
                Some(195),
                None,
                &[480480814][..]
            )
        );
    }
    let ids: Vec<i64> = sayings_of_scholar(&conn, 12426)
        .unwrap()
        .iter()
        .map(|(id, _, _)| *id)
        .collect();
    assert!(ids.len() > 18_000, "{}", ids.len());
    let mut without = Vec::new();
    for page in ids.chunks(500) {
        let rows = sayings_by_id(&conn, page).unwrap();
        for row in rows {
            if row.refs.is_empty() {
                without.push(row.say_id);
            } else {
                assert!(
                    row.refs.iter().all(|r| r.book_title.is_some()),
                    "{}",
                    row.say_id
                );
            }
        }
    }
    assert!(without.is_empty(), "{without:?}");
}

/// Every saying on a topic of the hadith sciences (269) cites its book's part and page and its passage, an element of
/// the node's text the viewer marks; Ibn al-Salah's on topic 3 is «مقدمة ابن الصلاح» 1/265.
#[test]
#[ignore = "needs a content.db"]
fn every_topic_saying_cites_its_passage() {
    let conn = open();
    let scholars: Vec<i64> = conn
        .prepare("SELECT DISTINCT scholar_id FROM expression_saying ORDER BY scholar_id")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let (mut total, mut by_tag) = (0, BTreeMap::<String, usize>::new());
    let mut missing = Vec::new();
    for scholar in scholars {
        for (topic, _) in topics_of_scholar(&conn, scholar).unwrap() {
            for s in sayings(&conn, topic, scholar).unwrap() {
                total += 1;
                assert_eq!(s.refs.len(), 1, "{topic} {scholar}");
                let r = &s.refs[0];
                assert_eq!(r.node_id, s.service_node_id);
                assert!(r.book_title.is_some() && r.part.is_some() && r.page.is_some());
                let [link] = r.link_ids[..] else {
                    missing.push((topic, scholar));
                    continue;
                };
                match tags_of(&conn, r.node_id).get(&link.to_string()) {
                    None => missing.push((topic, scholar)),
                    Some(tags) => {
                        let mut tags = tags.clone();
                        tags.sort();
                        tags.dedup();
                        assert!(
                            tags.iter().any(|t| MARKED_TAGS.contains(&t.as_str())),
                            "{topic} {scholar}: {tags:?}"
                        );
                        *by_tag.entry(tags.join("+")).or_default() += 1;
                    }
                }
            }
        }
    }
    println!(
        "{total} topic sayings; their passage's tags: {by_tag:?}; not in the text: {missing:?}"
    );
    assert_eq!(total, 269);
    assert!(missing.is_empty(), "{missing:?}");
    let ibn_salah = sayings(&conn, 3, 484).unwrap();
    assert_eq!(
        cited(&ibn_salah[0].refs[0]),
        (
            746467,
            Some("مقدمة ابن الصلاح"),
            Some(1),
            Some(265),
            None,
            &[70001001][..]
        )
    );
}
