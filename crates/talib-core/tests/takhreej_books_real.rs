//! The takhreej and ilal books' passages on a hadith («في كتب التخريج والعلل», `hadith_service` type 8) on the real
//! `content.db` (TALIB_CONTENT_DB): those of Sahih al-Bukhari 1 (by the death
//! of the book's author: العلل الواردة 2/191, تحفة الأشراف 8/90, البدر المنير 8/161, إتحاف المهرة 12/338), the
//! expected ones of two more hadith, the counts, and every passage the data names
//! found in its node, where the viewer marks it. And the takhreej whole (`narrations`), which the tree of the texts
//! draws: no narration of a hadith is lost between the lists of its groups, its chains and it.
//! Ignored by default: `cargo test -p talib-core --release --test takhreej_books_real -- --ignored --nocapture`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use talib_core::isnad::{TreeScope, chain_tree};
use talib_core::takhreej::{hadiths_sharing_a_group, narrations, takhreej_books};

fn open() -> rusqlite::Connection {
    let path = std::env::var("TALIB_CONTENT_DB").expect("TALIB_CONTENT_DB");
    talib_core::content::ContentDb::open(Path::new(&path))
        .unwrap()
        .into_connection()
}

/// Sahih al-Bukhari 1 (node 5): the four books by their authors' death, each with its part and page, its node and the
/// passage the data names (none for تحفة الأشراف and إتحاف المهرة, whose rows give 0).
#[test]
#[ignore = "needs a content.db"]
fn bukhari_1_is_in_four_takhreej_books_in_order() {
    let conn = open();
    let got: Vec<_> = takhreej_books(&conn, 5)
        .unwrap()
        .into_iter()
        .map(|r| {
            (
                r.node_id,
                r.book_id,
                r.book_title.unwrap_or_default(),
                r.part,
                r.page,
                r.link_ids,
            )
        })
        .collect();
    let want = [
        (
            753980,
            75,
            "العلل الواردة في الأحاديث النبوية",
            2,
            191,
            vec![75002152],
        ),
        (921675, 93, "تحفة الأشراف بمعرفة الأطراف", 8, 90, vec![]),
        (
            744174,
            65,
            "البدر المنير في تخريج الأحاديث والآثار الواقعة في الشرح الكبير",
            8,
            161,
            vec![65020802],
        ),
        (
            892815,
            90,
            "إتحاف المهرة بالفوائد المبتكرة من أطراف العشرة",
            12,
            338,
            vec![],
        ),
    ];
    let want: Vec<_> = want
        .into_iter()
        .map(|(n, b, t, p, g, l)| (n, b, t.to_owned(), Some(p), Some(g), l))
        .collect();
    assert_eq!(got, want);
    let ilal: Option<String> = conn
        .query_row("SELECT t(content) FROM node WHERE id = 753980", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert!(ilal.unwrap().contains("<متن ربط=\"75002152\""));
}

/// The nodes expected, in order: two books of the same death year (التلخيص الحبير and إتحاف المهرة, 852) by node, and three
/// passages of one book.
#[test]
#[ignore = "needs a content.db"]
fn the_order_is_by_the_authors_death_then_the_node() {
    let conn = open();
    for (hadith, nodes) in [
        (8522, vec![920354, 739691, 890193]),
        (16774, vec![922825, 922831, 923387, 894704]),
        (18098, vec![756459, 907927, 874027, 874028]),
        (24463, vec![752108, 920134, 889813]),
    ] {
        let got: Vec<i64> = takhreej_books(&conn, hadith)
            .unwrap()
            .iter()
            .map(|r| r.node_id)
            .collect();
        assert_eq!(got, nodes, "hadith {hadith}");
    }
}

/// 511,713 rows over 204,751 hadith, 122,345 naming a passage; 485,754 references shown (a node once per hadith);
/// every node has its part and page. Of the 32,988 passages named (a node and a link), 32,530 are in their node, where
/// the viewer marks them: a `<متن>` (31,845), a saying `<قول>` (162), or both sharing the link (523: the saying is
/// marked); 458 name an element their node does not have (its paragraph's number and an item past its last, as
/// 63001374 in node 734520, whose elements end at 63001373; 4,335 rows): the node opens, nothing is marked.
#[test]
#[ignore = "needs a content.db"]
fn every_takhreej_book_passage_is_found_in_its_node() {
    let conn = open();
    let count = |sql: &str| -> i64 { conn.query_row(sql, [], |r| r.get(0)).unwrap() };
    assert_eq!(
        count("SELECT count(*) FROM hadith_service WHERE type_id = 8"),
        511_713
    );
    assert_eq!(
        count("SELECT count(DISTINCT hadith_id) FROM hadith_service WHERE type_id = 8"),
        204_751
    );
    assert_eq!(
        count("SELECT count(*) FROM hadith_service WHERE type_id = 8 AND reserve > 0"),
        122_345
    );
    assert_eq!(
        count(
            "SELECT count(*) FROM (SELECT DISTINCT hadith_id, service_node_id FROM hadith_service WHERE type_id = 8)"
        ),
        485_754
    );
    assert_eq!(
        count(
            "SELECT count(*) FROM hadith_service s JOIN node n ON n.id = s.service_node_id
             WHERE s.type_id = 8 AND (n.part_num IS NULL OR n.page_num IS NULL)"
        ),
        0,
        "a takhreej book's node without its part or page"
    );
    let rows: Vec<(i64, i64, i64)> = conn
        .prepare(
            "SELECT service_node_id, reserve, count(*) FROM hadith_service WHERE type_id = 8 AND reserve > 0
             GROUP BY service_node_id, reserve ORDER BY service_node_id",
        )
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let mut node = -1;
    let mut tags_of: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut by_tag: BTreeMap<String, usize> = BTreeMap::new();
    let mut missing = Vec::new();
    let mut missing_rows = 0;
    for (n, link, times) in &rows {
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
            None => {
                missing.push((*n, *link));
                missing_rows += times;
            }
            Some(tags) => *by_tag.entry(tags.join("+")).or_default() += 1,
        }
    }
    println!(
        "{} passages (node, link): by their elements' tags {by_tag:?}; not in their node: {} ({missing_rows} rows)",
        rows.len(),
        missing.len()
    );
    assert_eq!(rows.len(), 32_988);
    assert!(missing.len() <= 458, "not in their node: {}", missing.len());
    assert_eq!(missing[0], (734520, 63001374));
    // a matn, a saying, or both: the viewer marks a saying with the link, else a matn (PieceText)
    for tags in by_tag.keys() {
        assert!(
            tags.split('+').all(|t| t == "متن" || t == "قول")
                && tags.split('+').filter(|t| *t == "متن").count() <= 1,
            "{tags}"
        );
    }
}

/// Six hadith of hadith books have passages in the takhreej books but not the takhreej flag: «التخريج» is offered
/// for them all the same.
#[test]
#[ignore = "needs a content.db"]
fn takhreej_is_offered_for_every_hadith_with_takhreej_books() {
    let conn = open();
    let unflagged: Vec<i64> = conn
        .prepare(
            "SELECT DISTINCT s.hadith_id FROM hadith_service s JOIN node n ON n.id = s.hadith_id
             JOIN hadith h ON h.node_id = n.id
             WHERE s.type_id = 8 AND n.services_mask IS NOT NULL AND n.services_mask & 1 = 0 ORDER BY 1",
        )
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(unflagged.len(), 6, "{unflagged:?}");
    for h in unflagged {
        let services = talib_core::services::hadith_services(&conn, h).unwrap();
        assert!(
            services.iter().any(|s| s.code == "takhreej"),
            "hadith {h}: {services:?}"
        );
    }
}

/// The tree of the texts (the التخريج screen) draws the narrations at the ends of the chains, and apart those the data
/// has no chain of: together they are the hadiths of its groups, as the reader's panel counts them, no more and no
/// fewer. Over 500 hadiths spread over the books, and the largest (148001, 703 narrations of three groups).
#[test]
#[ignore = "needs a content.db"]
fn no_narration_is_lost_between_the_groups_and_the_chains() {
    let conn = open();
    let all: Vec<i64> = conn
        .prepare("SELECT h.node_id FROM hadith h JOIN node n ON n.id = h.node_id WHERE n.is_paragraph ORDER BY 1")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let sample = all
        .iter()
        .step_by(all.len() / 500)
        .copied()
        .chain([5, 5412, 2554, 148_001, 122_877]);
    let (mut hadiths, mut texts, mut without_chain, mut alone, mut in_groups) = (0, 0, 0, 0, 0);
    for h in sample {
        let got = narrations(&conn, h).unwrap();
        let ids: BTreeSet<i64> = got.iter().map(|n| n.id).collect();
        assert_eq!(ids.len(), got.len(), "hadith {h}: a narration twice");
        let mut shared: BTreeSet<i64> = hadiths_sharing_a_group(&conn, h)
            .unwrap()
            .into_iter()
            .collect();
        shared.insert(h);
        assert_eq!(ids, shared, "hadith {h}");
        let tree = chain_tree(&conn, h, TreeScope::Takhreej).unwrap();
        let ends: BTreeSet<i64> = tree
            .nodes
            .iter()
            .flat_map(|n| n.ends.iter().copied())
            .collect();
        assert!(
            ends.is_subset(&ids),
            "hadith {h}: an end not in its takhreej"
        );
        assert!(
            got.iter()
                .all(|n| n.author.is_some() && n.cited_as.is_some() && n.page.is_some()),
            "hadith {h}: a narration without what cites it"
        );
        hadiths += 1;
        texts += ids.len();
        without_chain += ids.difference(&ends).count();
        alone += usize::from(ids.len() == 1);
        in_groups += usize::from(
            got.iter()
                .flat_map(|n| &n.groups)
                .collect::<BTreeSet<_>>()
                .len()
                > 1,
        );
    }
    println!(
        "{hadiths} hadiths: {texts} narrations, {without_chain} without a chain; {alone} alone, {in_groups} of more than one group"
    );
    assert!(hadiths > 500 && without_chain > 0 && alone > 0 && in_groups > 0);
}
