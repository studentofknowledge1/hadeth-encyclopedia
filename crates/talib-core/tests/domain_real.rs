//! The domain calls rewritten for speed give, on the real `content.db` (TALIB_CONTENT_DB), what their definitions give
//! for every subject, hadith and book end; and the facts of the data they rely on hold.
//! Ignored by default (about a minute): `cargo test -p talib-core --release --test domain_real -- --ignored --nocapture`.

use std::collections::{BTreeSet, HashMap};
use std::path::Path;

use rusqlite::Connection;
use talib_core::mentions::Kind;
use talib_core::{counterparts, isnad, narrators, nodes, services, takhreej, trees};

fn conn() -> Connection {
    let path = std::env::var("TALIB_CONTENT_DB").expect("TALIB_CONTENT_DB");
    talib_core::content::ContentDb::open(Path::new(&path))
        .unwrap()
        .into_connection()
}

fn pairs(conn: &Connection, sql: &str) -> Vec<(i64, i64)> {
    let mut stmt = conn.prepare(sql).unwrap();
    stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

#[test]
#[ignore = "needs a content.db"]
fn no_parent_comes_after_its_child() {
    // nodes::ancestors reverses its walk to give the root first, and the subject walk ends on a cycle: both rely on
    // the trees being ordered (every parent before its child), so no cycle can exist
    let conn = conn();
    for table in ["node", "subject"] {
        let late: i64 = conn
            .query_row(
                &format!("SELECT count(*) FROM {table} WHERE parent_id >= id"),
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(late, 0, "{table}: rows whose parent does not come first");
    }
}

#[test]
#[ignore = "needs a content.db"]
fn the_neighbours_at_the_ends_of_every_book_stay_in_the_book() {
    // the walk to the next / previous paragraph now stops at the first node of another book; it differs from a walk
    // over the whole table only where the book has no paragraph left on that side: the nodes before its first
    // paragraph and from its last paragraph on. Every such node of every book is checked against window functions.
    let conn = conn();
    let mut stmt = conn
        .prepare(
            "WITH p AS (SELECT id, book_id,
                          LEAD(id) OVER (PARTITION BY book_id ORDER BY id) AS next,
                          LAG(id) OVER (PARTITION BY book_id ORDER BY id) AS prev
                        FROM node WHERE is_paragraph = 1),
                  ends AS (SELECT book_id, min(id) AS first, max(id) AS last FROM p GROUP BY book_id)
             SELECT n.id, n.is_paragraph = 1, b.first_paragraph_prev_id, b.last_paragraph_next_id, p.next, p.prev,
                    (SELECT min(q.id) FROM p q WHERE q.book_id = n.book_id AND q.id >= n.id)
             FROM node n JOIN book b ON b.id = n.book_id LEFT JOIN ends e ON e.book_id = n.book_id
             LEFT JOIN p ON p.id = n.id
             WHERE e.first IS NULL OR n.id <= e.first OR n.id >= e.last
             ORDER BY n.id",
        )
        .unwrap();
    type Expected = (
        i64,
        bool,
        Option<i64>,
        Option<i64>,
        Option<i64>,
        Option<i64>,
        Option<i64>,
    );
    let rows: Vec<Expected> = stmt
        .query_map([], |r| {
            Ok((
                r.get(0)?,
                r.get::<_, Option<bool>>(1)?.unwrap_or(false),
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
                r.get(5)?,
                r.get(6)?,
            ))
        })
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert!(
        rows.len() >= 490,
        "only {} nodes at the ends of the books",
        rows.len()
    );
    for (id, para, first_prev, last_next, next, prev, at_or_after) in rows {
        let n = nodes::node(&conn, id).unwrap().unwrap();
        let want = if para {
            (next.or(last_next), prev.or(first_prev), Some(id))
        } else {
            (Some(0), Some(0), at_or_after)
        };
        assert_eq!(
            (n.next_paragraph, n.prev_paragraph, n.paragraph_id),
            want,
            "node {id}"
        );
    }
}

#[test]
#[ignore = "needs a content.db"]
fn the_hits_of_every_subject_are_those_of_the_subjects_under_it() {
    let conn = conn();
    let parent: Vec<(i64, i64)> = pairs(
        &conn,
        "SELECT id, COALESCE(parent_id, 0) FROM subject ORDER BY id",
    );
    let mut hits: HashMap<i64, Vec<i64>> = HashMap::new();
    // those that are texts of our books, as a search of the subject finds them
    for (s, n) in pairs(
        &conn,
        "SELECT h.subject_id, h.node_id FROM subject_hit h JOIN node n ON n.id = h.node_id WHERE n.is_leaf",
    ) {
        hits.entry(s).or_default().push(n);
    }
    // the parents come first (no_parent_comes_after_its_child): walking the ids downwards, each subject's set is
    // complete when it is handed to its parent
    let mut under: HashMap<i64, BTreeSet<i64>> = HashMap::new();
    let mut checked = 0;
    for &(id, p) in parent.iter().rev() {
        let mut set = under.remove(&id).unwrap_or_default();
        set.extend(hits.get(&id).into_iter().flatten().copied());
        let got = trees::subject_hits(&conn, id).unwrap();
        assert!(
            got.iter().copied().eq(set.iter().copied()),
            "subject {id}: {} ids, expected {}",
            got.len(),
            set.len()
        );
        checked += 1;
        under.entry(p).or_default().extend(set);
    }
    assert_eq!(checked, parent.len());
}

#[test]
#[ignore = "needs a content.db"]
fn the_additions_of_every_hadith_are_its_matn_groups_less_its_takhreej_groups() {
    // the catalog view Shwahed now reads takhreej::additions; its definition: the hadiths of the matn groups of a
    // hadith that are in none of its takhreej groups
    let conn = conn();
    let group_members = |table: &str| {
        let mut groups_of: HashMap<i64, Vec<i64>> = HashMap::new();
        let mut members: HashMap<i64, Vec<i64>> = HashMap::new();
        for (h, g) in pairs(&conn, &format!("SELECT hadith_id, group_id FROM {table}")) {
            groups_of.entry(h).or_default().push(g);
            members.entry(g).or_default().push(h);
        }
        (groups_of, members)
    };
    let (matn_of, matn_members) = group_members("matn_group_member");
    let (takhreej_of, takhreej_members) = group_members("takhreej");
    let reach =
        |of: &HashMap<i64, Vec<i64>>, members: &HashMap<i64, Vec<i64>>, h: i64| -> BTreeSet<i64> {
            let groups: BTreeSet<i64> = of.get(&h).into_iter().flatten().copied().collect();
            groups
                .iter()
                .flat_map(|g| members[g].iter().copied())
                .collect()
        };
    let mut hadiths: Vec<i64> = matn_of.keys().copied().collect();
    hadiths.sort_unstable();
    for h in hadiths {
        let in_takhreej = reach(&takhreej_of, &takhreej_members, h);
        let want: BTreeSet<i64> = reach(&matn_of, &matn_members, h)
            .difference(&in_takhreej)
            .copied()
            .collect();
        let got: BTreeSet<i64> = takhreej::additions(&conn, h).unwrap().into_iter().collect();
        assert_eq!(got, want, "hadith {h}");
        let sharing: BTreeSet<i64> = takhreej::hadiths_sharing_a_group(&conn, h)
            .unwrap()
            .into_iter()
            .collect();
        assert_eq!(
            sharing, in_takhreej,
            "hadith {h}: the hadiths of its takhreej groups"
        );
    }
}

#[test]
#[ignore = "needs a content.db"]
fn the_commentaries_of_five_hadith_are_all_there_by_book() {
    // the texts and books expected: البخاري 1، 7، مسلم 1218، أبو داود 2369، الموطأ (92 of its first numbering)
    let conn = conn();
    for (hadith, texts, books) in [
        (5, 23, 9),
        (11, 25, 7),
        (15_048, 131, 13),
        (92_207, 2, 1),
        (20_730, 14, 8),
    ] {
        let ids = services::commentaries(&conn, hadith).unwrap();
        let mut of: Vec<i64> = nodes::cards_by_ids(&conn, &ids)
            .unwrap()
            .iter()
            .map(|c| c.book_id)
            .collect();
        of.sort_unstable();
        of.dedup();
        assert_eq!((ids.len(), of.len()), (texts, books), "{hadith}");
    }
    // the first of البخاري 1: its own in فتح الباري, then the others there; its own in عمدة القاري
    assert_eq!(
        services::commentaries(&conn, 5).unwrap()[..8],
        [
            344_857, 344_955, 348_782, 350_593, 352_331, 354_709, 355_095, 391_793
        ]
    );
}

#[test]
#[ignore = "needs a content.db"]
fn the_witnesses_of_bukhari_1_and_7_are_under_their_men() {
    // the men expected: ابن مسعود alone; خالد بن الوليد، إبراهيم النخعي، مجاهد، أبو بكر الصديق
    let conn = conn();
    let of = |h| -> Vec<(i64, Vec<i64>)> {
        takhreej::witnesses(&conn, h)
            .unwrap()
            .into_iter()
            .map(|w| (w.narrator_id, w.hadith_ids))
            .collect()
    };
    assert_eq!(of(5), [(3913, vec![310_899])]);
    let khalid = vec![
        304_718, 276_514, 276_731, 276_732, 276_736, 58_674, 209_157, 213_057, 213_058, 118_231,
    ];
    let followers = vec![267_208, 276_512, 224_447];
    let got = of(11);
    assert_eq!(
        got.iter().map(|(_, h)| h.clone()).collect::<Vec<_>>(),
        [
            khalid,
            followers.clone(),
            followers,
            vec![192_368, 209_157, 213_058]
        ]
    );
    assert_eq!(
        got.iter().map(|(m, _)| *m).collect::<Vec<_>>(),
        [1764, 128, 5410, 3783]
    );
}

#[test]
#[ignore = "needs a content.db"]
fn the_chains_of_every_hadith_are_read_whole() {
    let conn = conn();
    let mut narrators: HashMap<i64, Vec<i64>> = HashMap::new();
    for (i, n) in pairs(
        &conn,
        "SELECT isnad_id, narrator_id FROM isnad_narrator ORDER BY isnad_id, pos",
    ) {
        narrators.entry(i).or_default().push(n);
    }
    let known: BTreeSet<i64> = pairs(&conn, "SELECT id, id FROM isnad")
        .into_iter()
        .map(|p| p.0)
        .collect();
    let mut chains: HashMap<i64, BTreeSet<i64>> = HashMap::new();
    for (h, i) in pairs(&conn, "SELECT hadith_id, isnad_id FROM hadith_isnad") {
        chains.entry(h).or_default().insert(i);
    }
    let mut hadiths: Vec<i64> = chains.keys().copied().collect();
    hadiths.sort_unstable();
    for h in hadiths {
        let want: Vec<(i64, Vec<i64>)> = chains[&h]
            .iter()
            .filter(|i| known.contains(i))
            .map(|&i| (i, narrators.get(&i).cloned().unwrap_or_default()))
            .collect();
        let got: Vec<(i64, Vec<i64>)> = isnad::isnads_of_hadith(&conn, h)
            .unwrap()
            .into_iter()
            .map(|c| (c.id, c.narrators))
            .collect();
        assert_eq!(got, want, "hadith {h}");
    }
}

#[test]
#[ignore = "needs a content.db"]
fn the_hadiths_of_a_student_from_a_teacher_are_those_counted_for_the_link() {
    // narrators::hadiths_from reads the chains for a link the teacher and student lists count from narrator_teacher:
    // the two agree on the heaviest links, on every fiftieth and on the links of the data's two flaws (its time:
    // tests/performance.rs, apart from this file's tests, which read the whole db beside it). The flaws: hadith 1910425
    // has chains but no node (each of the 8 links of its chains is counted one more than the hadiths there are to
    // show), and 109125 from 109109 is counted 0 for a hadith there is (326861)
    let conn = conn();
    let mut stmt = conn
        .prepare(
            "SELECT student_id, teacher_id, hadiths_count FROM narrator_teacher
             WHERE rowid % 50 = 0 OR rowid IN (SELECT rowid FROM narrator_teacher ORDER BY hadiths_count DESC LIMIT 300)
               OR (student_id, teacher_id) IN (SELECT s.narrator_id, t.narrator_id FROM hadith_isnad hi
                 JOIN isnad_narrator s ON s.isnad_id = hi.isnad_id
                 JOIN isnad_narrator t ON t.isnad_id = s.isnad_id AND t.pos = s.pos - 1 WHERE hi.hadith_id = 1910425)
               OR (student_id, teacher_id) = (109125, 109109)",
        )
        .unwrap();
    let links: Vec<(i64, i64, i64)> = stmt
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert!(links.len() > 3000);
    let unshown: BTreeSet<(i64, i64)> = pairs(
        &conn,
        "SELECT DISTINCT s.narrator_id, t.narrator_id FROM hadith_isnad hi JOIN isnad_narrator s ON s.isnad_id = hi.isnad_id
         JOIN isnad_narrator t ON t.isnad_id = s.isnad_id AND t.pos = s.pos - 1 WHERE hi.hadith_id = 1910425",
    )
    .into_iter()
    .collect();
    assert_eq!(unshown.len(), 8);
    assert_eq!(
        narrators::hadiths_from(&conn, 109125, 109109).unwrap(),
        [326861]
    );
    for (student, teacher, count) in &links {
        let ids = narrators::hadiths_from(&conn, *student, *teacher).unwrap();
        let shown = match (*student, *teacher) {
            (109125, 109109) => 1,
            link if unshown.contains(&link) => count - 1,
            _ => *count,
        };
        assert_eq!(
            i64::try_from(ids.len()).unwrap(),
            shown,
            "{student} from {teacher}"
        );
        assert!(
            ids.windows(2).all(|w| w[0] < w[1]),
            "{student} from {teacher}: ascending, each once"
        );
    }
}

#[test]
#[ignore = "needs a content.db"]
fn a_narrators_hadiths_are_his_chains_and_a_mention_in_the_text_is_apart() {
    // «الروايات» and the header count the hadiths whose chains hold him; the hadiths
    // whose text names him and whose chains do not are apart («ذُكر في المتن»)
    let conn = conn();
    let total = |id: i64| -> i64 {
        narrators::chain_books(&conn, id)
            .unwrap()
            .iter()
            .map(|b| b.2)
            .sum()
    };
    // أبو هريرة: his chains give 25,515 hadiths (his text 25,576), each counted in one book; 62 name him in their
    // text only, and 17 of them mention him, the others in a further chain, a follow-up or a remark
    let chains = narrators::chain_hadiths(&conn, 3320).unwrap();
    assert_eq!(chains.len(), 25_515);
    assert_eq!(narrators::chain_hadith_count(&conn, 3320).unwrap(), 25_515);
    assert_eq!(total(3320), 25_515);
    let named = narrators::mentions(&conn, 3320).unwrap();
    assert_eq!((named.mentioned.len(), named.others.len()), (17, 45));
    assert!(
        named
            .mentioned
            .iter()
            .chain(&named.others)
            .all(|m| chains.binary_search(&m.node_id).is_err())
    );
    let mentioned = |id| -> Vec<i64> {
        let found = narrators::mentions(&conn, id).unwrap();
        found.mentioned.iter().map(|m| m.node_id).collect()
    };
    // ابن أدهم: named in the story of البيهقي 14651 (node 136583), not in its chain
    assert_eq!(mentioned(25), [136_583]);
    assert!(
        !narrators::chain_hadiths_in_book(&conn, 25, 17)
            .unwrap()
            .contains(&136_583)
    );
    assert_eq!(total(25), 11);
    // علي بن طلق: مسند أحمد 16547 (node 167104) takes the chain of the hadith before it («قال:»): his, by the chain
    assert!(
        narrators::chain_hadiths_in_book(&conn, 4554, 8)
            .unwrap()
            .contains(&167_104)
    );
    assert_eq!(total(4554), 29);
    assert!(mentioned(4554).is_empty());
    // همام بن منبه: البخاري 2055 and 3633 name him in a second chain («وقال همام، عن أبي هريرة…»): no mention
    let hammam = narrators::mentions(&conn, 6737).unwrap();
    assert!(hammam.mentioned.is_empty());
    let kind = |node| {
        hammam
            .others
            .iter()
            .find(|m| m.node_id == node)
            .map(|m| m.kind)
    };
    assert_eq!(kind(3_333), Some(Kind::OtherChain));
    assert_eq!(kind(5_691), Some(Kind::OtherChain));
}

#[test]
#[ignore = "needs a content.db"]
fn every_agreed_hadith_has_its_counterpart() {
    // «متفق» of مقارنة المصنفات shows beside each hadith the same one in the other book: what counts it as agreed
    // (hadith_takhreej_book) and what gives its counterpart (the takhreej groups) say the same of every book and pair
    let conn = conn();
    let books: Vec<i64> = pairs(
        &conn,
        "SELECT DISTINCT n.book_id, 0 FROM hadith h JOIN node n ON n.id = h.node_id ORDER BY 1",
    )
    .into_iter()
    .map(|(b, _)| b)
    .collect();
    let listed: BTreeSet<(i64, i64)> = pairs(
        &conn,
        "SELECT t.node_id, t.book_id FROM hadith_takhreej_book t JOIN node n ON n.id = t.node_id
         JOIN hadith h ON h.node_id = n.id WHERE t.book_id <> n.book_id",
    )
    .into_iter()
    .collect();
    let grouped: BTreeSet<(i64, i64)> = pairs(
        &conn,
        "SELECT DISTINCT t1.hadith_id, n2.book_id FROM takhreej t1 JOIN takhreej t2 ON t2.group_id = t1.group_id
         JOIN hadith h1 ON h1.node_id = t1.hadith_id JOIN node n1 ON n1.id = t1.hadith_id
         JOIN hadith h2 ON h2.node_id = t2.hadith_id JOIN node n2 ON n2.id = t2.hadith_id WHERE n1.book_id <> n2.book_id",
    )
    .into_iter()
    .collect();
    assert_eq!(books.len(), 33);
    // eight hadiths of المعجم الكبير، السنن الكبرى and مسند البزار have books listed and no group in the data
    let apart: BTreeSet<i64> = listed.symmetric_difference(&grouped).map(|p| p.0).collect();
    assert_eq!(
        Vec::from_iter(apart),
        [83655, 83657, 206050, 311442, 323084, 323086, 323360, 324584]
    );
    // all of البخاري's agreed hadiths, 26,820 pairs, the first hadith's nearest is the
    // one the data calls «بمثله»
    let agreed = takhreej::compare_books(&conn, true, 1, &[2], false).unwrap();
    // the additions: 1,698 texts, and 4,143 titles of parts and chapters counted with them
    let additions = |texts| {
        takhreej::compare_books(&conn, false, 1, &[2], texts)
            .unwrap()
            .len()
    };
    assert_eq!((additions(false), additions(true)), (5_841, 1_698));
    assert_eq!(
        takhreej::compare_books(&conn, true, 1, &[2], true).unwrap(),
        agreed
    );
    let found = counterparts::counterparts(&conn, &agreed, &[2]).unwrap();
    assert_eq!((agreed.len(), found.len()), (5_714, 5_714));
    assert_eq!(
        found.iter().map(|c| c.counterparts.len()).sum::<usize>(),
        26_820
    );
    assert!(
        found
            .iter()
            .all(|c| !c.counterparts.is_empty() && c.place.book_id == 1)
    );
    assert!(
        found
            .iter()
            .flat_map(|c| &c.counterparts)
            .all(|c| c.place.book_id == 2)
    );
}
