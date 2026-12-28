//! The sayings about a narrator by critic, on the real `content.db` (TALIB_CONTENT_DB): the references, the
//! critics' order, those with a verdict first, a critic's same
//! words in two books shown once, the 300 sayings the data gives no critic, and every passage found in its node's
//! text, where the viewer marks it.
//! Ignored by default: `cargo test -p talib-core --release --test sayings_real -- --ignored --nocapture`.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use talib_core::criticism::{CriticGroup, SayRef, sayings_by_critic, words_of};

/// The tags of a saying's own element in its node (`<نقد>`, `<قول>`, `<رتبة>`): the viewer marks these only (a `<متن>`
/// of the same node can carry the same number).
const PASSAGE_TAGS: [&str; 3] = ["نقد", "قول", "رتبة"];
use talib_core::unnamed_critics::Inferred;

fn open() -> rusqlite::Connection {
    let path = std::env::var("TALIB_CONTENT_DB").expect("TALIB_CONTENT_DB");
    talib_core::content::ContentDb::open(Path::new(&path))
        .unwrap()
        .into_connection()
}

/// A reference written out: «تهذيب التهذيب: (1 / 101)», with «برقم: (n)» for a hadith.
fn written(r: &SayRef) -> String {
    let mut s = format!(
        "{}: ({} / {})",
        r.book_title.as_deref().unwrap_or(""),
        r.part.unwrap_or(0),
        r.page.unwrap_or(0)
    );
    if let Some(n) = &r.hadith_number {
        s.push_str(&format!(" برقم: ({n})"));
    }
    s
}

fn group<'a>(groups: &'a [CriticGroup], name: &str) -> &'a CriticGroup {
    groups
        .iter()
        .find(|g| g.names == [name] && g.inferred.is_none())
        .unwrap_or_else(|| panic!("no group of {name}"))
}

#[test]
#[ignore = "needs a content.db"]
fn the_references_are_the_expected_ones() {
    let conn = open();
    let groups = sayings_by_critic(&conn, 3).unwrap();
    // آدم بن أبي إياس, critic محمد بن سعد
    let ibn_sad = group(&groups, "محمد بن سعد");
    let refs: Vec<(String, Option<&str>)> = ibn_sad
        .sayings
        .iter()
        .flat_map(|s| s.refs.iter().map(move |r| (written(r), s.text.as_deref())))
        .collect();
    assert_eq!(
        refs.iter().map(|(r, _)| r.as_str()).collect::<Vec<_>>(),
        [
            "تهذيب التهذيب: (1 / 101)",
            "تهذيب الكمال: (2 / 301)",
            "إكمال تهذيب الكمال: (2 / 29)"
        ]
    );
    assert_eq!(refs[0].1, Some("وقال ابن سعد : سمع من شعبة سماعا كثيرا"));
    // the passage: node 464599, the element <نقد ربط="49003698">
    let first = &ibn_sad.sayings[0].refs[0];
    assert_eq!(
        (first.node_id, first.link_ids.as_slice()),
        (464599, &[49003698][..])
    );
    // a hadith book's source gives the hadith's printed number (numbering_print1): مسند البزار (14 / 61) برقم (7512)
    let n: i64 = conn
        .query_row(
            "SELECT cs.narrator_id FROM critic_say cs JOIN critic_say_source s ON s.say_id = cs.id
             JOIN node n ON n.id = s.service_node_id JOIN book b ON b.id = n.book_id JOIN hadith h ON h.node_id = n.id
             WHERE b.title = 'مسند البزار' AND n.part_num = 14 AND n.page_num = 61 AND trim(h.numbering_print1) = '7512'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let all: Vec<String> = sayings_by_critic(&conn, n)
        .unwrap()
        .iter()
        .flat_map(|g| g.sayings.iter().flat_map(|s| s.refs.iter().map(written)))
        .collect();
    assert!(
        all.contains(&"مسند البزار: (14 / 61) برقم: (7512)".to_owned()),
        "{all:?}"
    );
}

#[test]
#[ignore = "needs a content.db"]
fn the_critics_come_by_their_verdict_then_their_first_row() {
    let conn = open();
    for narrator in [3, 2638, 2779, 1071, 11309, 7596, 2255] {
        // by critic, the least sort of his sayings, ties by the critic's first row
        let mut expected: Vec<(i64, i64, i64)> = conn
            .prepare(
                "SELECT c.critic_id, min(s.sort), min(c.seq) FROM critic_say s JOIN critic_say_critic c ON c.say_id = s.id
                 JOIN critic k ON k.id = c.critic_id WHERE s.narrator_id = ?1 GROUP BY c.critic_id",
            )
            .unwrap()
            .query_map([narrator], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        expected.sort_by_key(|&(_, sort, seq)| (sort, seq));
        let groups = sayings_by_critic(&conn, narrator).unwrap();
        // the critics alone in their groups, in the order given; the expected order of the same critics
        let got: Vec<i64> = groups
            .iter()
            .filter(|g| g.inferred.is_none() && g.critic_ids.len() == 1)
            .map(|g| g.critic_ids[0])
            .collect();
        // a critic with a saying of several critics may take his least kind or first row from it: those are left out
        let alone: Vec<i64> = got
            .iter()
            .copied()
            .filter(|c| {
                !groups
                    .iter()
                    .any(|g| g.critic_ids.len() > 1 && g.critic_ids.contains(c))
            })
            .collect();
        let wanted: Vec<i64> = expected
            .iter()
            .map(|r| r.0)
            .filter(|c| alone.contains(c))
            .collect();
        let alone_got: Vec<i64> = got.into_iter().filter(|c| alone.contains(c)).collect();
        println!("{narrator}: {} critics compared", alone_got.len());
        assert_eq!(alone_got, wanted, "narrator {narrator}");
        // within a critic, the sayings in the order of their rows
        for g in &groups {
            let seqs: Vec<i64> = g
                .sayings
                .iter()
                .map(|s| {
                    conn.query_row(
                        "SELECT min(seq) FROM critic_say_critic WHERE say_id = ?1",
                        [s.say_ids[0]],
                        |r| r.get(0),
                    )
                    .unwrap()
                })
                .collect();
            assert!(seqs.is_sorted(), "narrator {narrator}, {:?}", g.names);
        }
    }
}

#[test]
#[ignore = "needs a content.db"]
fn a_critics_same_words_in_two_books_are_shown_once() {
    let conn = open();
    // الجلد بن أيوب: «وقال الدارقطني : متروك» in لسان الميزان and تعجيل المنفعة (cause A1)
    let groups = sayings_by_critic(&conn, 7596).unwrap();
    let daraqutni = group(&groups, "الدارقطني");
    let matrouk: Vec<_> = daraqutni
        .sayings
        .iter()
        .filter(|s| s.text.as_deref() == Some("وقال الدارقطني : متروك"))
        .collect();
    assert_eq!(matrouk.len(), 1);
    let mut said = matrouk[0].say_ids.clone();
    said.sort_unstable();
    assert_eq!(said, [89791, 89809]);
    let mut refs: Vec<String> = matrouk[0].refs.iter().map(written).collect();
    refs.sort();
    assert_eq!(
        refs,
        [
            "تعجيل المنفعة بزوائد رجال الأئمة الأربعة: (1 / 392)",
            "لسان الميزان: (2 / 483)"
        ]
    );
    // إياس بن صبيح: «مقبول» twice in one entry of the Taqrib (cause C): one text, one reference
    let groups = sayings_by_critic(&conn, 11309).unwrap();
    let maqbul: Vec<_> = groups
        .iter()
        .flat_map(|g| &g.sayings)
        .filter(|s| s.say_ids.contains(&166708))
        .collect();
    assert_eq!(maqbul[0].say_ids, [166708, 166709]);
    assert_eq!(maqbul[0].refs.len(), 1);
    // سالم بن نوح: Nasa'i's words tagged النسائي in one book and ابن حجر in the other (cause B2) stay apart
    let groups = sayings_by_critic(&conn, 2255).unwrap();
    let laysa: Vec<_> = groups
        .iter()
        .flat_map(|g| &g.sayings)
        .filter(|s| s.say_ids.contains(&26146) || s.say_ids.contains(&26154))
        .collect();
    assert_eq!(laysa.len(), 2);
}

#[test]
#[ignore = "needs a content.db"]
fn the_sayings_without_a_critic_are_named_and_marked() {
    let conn = open();
    // صالح بن نبهان: Ibn Hajar's Taqrib grade, under ابن حجر, marked as the program's (from the book)
    let groups = sayings_by_critic(&conn, 2869).unwrap();
    let g = groups
        .iter()
        .find(|g| g.sayings.iter().any(|s| s.say_ids.contains(&155871)))
        .unwrap();
    assert_eq!(
        (g.names.as_slice(), g.inferred, g.critic_ids.as_slice()),
        (
            &["ابن حجر".to_owned()][..],
            Some(Inferred::Book),
            &[221280][..]
        )
    );
    assert_eq!(written(&g.sayings[0].refs[0]), "تقريب التهذيب: (1 / 448)");
    // every one of the 300: a speaker or «قائل غير معيَّن», and a reference
    let narrators: Vec<i64> = conn
        .prepare(
            "SELECT DISTINCT s.narrator_id FROM critic_say s JOIN critic_say_critic c ON c.say_id = s.id
             WHERE c.critic_id = 0",
        )
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let mut by: BTreeMap<String, usize> = BTreeMap::new();
    let mut seen = 0;
    for n in narrators {
        for g in sayings_by_critic(&conn, n).unwrap() {
            let nobody = g.names.is_empty();
            if g.inferred.is_none() && !nobody {
                continue;
            }
            for s in &g.sayings {
                let unnamed = s
                    .say_ids
                    .iter()
                    .filter(|&&id| {
                        conn.query_row(
                            "SELECT count(*) FROM critic_say_critic WHERE say_id = ?1 AND critic_id = 0",
                            [id],
                            |r| r.get::<_, i64>(0),
                        )
                        .unwrap()
                            > 0
                    })
                    .count();
                if unnamed == 0 {
                    continue;
                }
                seen += unnamed;
                assert!(!s.refs.is_empty(), "{:?}", s.say_ids);
                let who = if nobody {
                    "قائل غير معيَّن".to_owned()
                } else {
                    format!("{} ({:?})", g.names.join("، "), g.inferred.unwrap())
                };
                *by.entry(who).or_default() += unnamed;
            }
        }
    }
    for (who, n) in &by {
        println!("{n:>4} {who}");
    }
    assert_eq!(seen, 300);
    assert_eq!(by.get("قائل غير معيَّن"), Some(&7));
    // Ibn Hajar's six books (192) less those of (b) and (c) in them (2 in the Taqrib, 1 in al-Isaba, 11 in Lisan)
    assert_eq!(by.get("ابن حجر (Book)"), Some(&178));
}

#[test]
#[ignore = "needs a content.db"]
fn every_passage_is_in_its_nodes_text() {
    let conn = open();
    let rows: Vec<(i64, i64, i64, Option<String>)> = conn
        .prepare(
            "SELECT s.say_id, s.service_node_id, s.link_id, t(cs.text) FROM critic_say_source s
             JOIN critic_say cs ON cs.id = s.say_id
             JOIN node n ON n.id = s.service_node_id WHERE s.link_id <> 0 ORDER BY s.service_node_id",
        )
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let mut node = -1;
    // the elements of a saying's tags in the node, by their link: their words
    let mut links: HashMap<String, Vec<String>> = HashMap::new();
    let mut missing = Vec::new();
    let (mut one, mut shared, mut told) = (0, 0, 0);
    for (say, n, link, text) in &rows {
        if *n != node {
            node = *n;
            let content: Option<String> = conn
                .query_row("SELECT t(content) FROM node WHERE id = ?1", [n], |r| {
                    r.get(0)
                })
                .unwrap();
            links.clear();
            for e in talib_core::markup::parse(content.as_deref().unwrap_or("")).unwrap_or_default()
            {
                if let (Some(l), true) = (e.link(), PASSAGE_TAGS.contains(&e.tag.as_str())) {
                    links
                        .entry(l.to_owned())
                        .or_default()
                        .push(words_of(&e.text));
                }
            }
        }
        match links.get(&link.to_string()) {
            None => missing.push((*say, *n, *link)),
            Some(found) if found.len() == 1 => one += 1,
            Some(found) => {
                shared += 1;
                let words = words_of(text.as_deref().unwrap_or(""));
                if found.iter().filter(|w| **w == words).count() == 1 {
                    told += 1;
                }
            }
        }
    }
    println!(
        "{} passages: {one} on one element, {shared} on several ({told} of them told apart by the words), {} not in \
         the text {:?}",
        rows.len(),
        missing.len(),
        &missing[..missing.len().min(10)]
    );
    assert!(missing.len() * 500 < rows.len(), "{}", missing.len());
    assert!(shared * 100 < rows.len(), "{shared}");
}
