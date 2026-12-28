//! The judgments on hadiths («الحكم على الحديث») with their scholar and references, on the real `content.db`
//! (TALIB_CONTENT_DB): Abu Dawud 1 (the text, «العلل الواردة في الأحاديث النبوية: (7 / 111)»,
//! the scholar: الدارقطني), and every judgment's passage found in its source's text, where the viewer marks it.
//! A scholar's verdicts a page at a time, filtered as the window filters (the window's own filter, run by node, gives
//! the same answer).
//! Ignored by default: `cargo test -p talib-core --release --test judgments_real -- --ignored --nocapture`.

use std::collections::BTreeMap;
use std::path::Path;

use talib_core::filter::Needle;
use talib_core::judgments::{Verdict, judgment, judgments_by_scholar, verdicts_of_scholar};

#[path = "support/window_filter.rs"]
mod window_filter;
use window_filter::windows_filter;

/// The tags the viewer marks as a saying's passage (PieceText's PASSAGE_TAGS).
const PASSAGE_TAGS: [&str; 4] = ["نقد", "قول", "رتبة", "نقد_الراوي"];

fn open() -> rusqlite::Connection {
    let path = std::env::var("TALIB_CONTENT_DB").expect("TALIB_CONTENT_DB");
    talib_core::content::ContentDb::open(Path::new(&path))
        .unwrap()
        .into_connection()
}

/// Abu Dawud 1 (node 89054): one judgment, al-Daraqutni's in his «العلل», at part 7, page 111, its passage marked.
#[test]
#[ignore = "needs a content.db"]
fn abu_dawud_1_is_judged_by_al_daraqutni_in_al_ilal_7_111() {
    let conn = open();
    let groups = judgments_by_scholar(&conn, 89054).unwrap();
    assert_eq!(groups.len(), 1);
    let g = &groups[0];
    assert_eq!(g.scholar_id, Some(12982));
    assert_eq!(g.scholar_name.as_deref(), Some("الدارقطني"));
    assert_eq!(g.judgments.len(), 1);
    let j = &g.judgments[0];
    assert_eq!(j.judgment_ids, [480389]);
    assert_eq!(j.text.as_deref(), Some("والصحيح حديث المغيرة"));
    assert_eq!(j.refs.len(), 1);
    let r = &j.refs[0];
    assert_eq!(
        (
            r.node_id,
            r.book_id,
            r.book_title.as_deref(),
            r.part,
            r.page,
            r.hadith_number.as_deref()
        ),
        (
            755060,
            75,
            Some("العلل الواردة في الأحاديث النبوية"),
            Some(7),
            Some(111),
            None
        )
    );
    assert_eq!(r.link_ids, [75012442]);
    // the route by id says the same
    let one = judgment(&conn, 480389).unwrap().unwrap();
    assert_eq!(one.scholar_name.as_deref(), Some("الدارقطني"));
    assert_eq!(one.refs, j.refs);
}

/// A judgment said by a compiler after a hadith of his book (`is_hadith_node`): al-Tirmidhi's in his Jami', with the
/// hadith's printed number, as a reference to a hadith is cited.
#[test]
#[ignore = "needs a content.db"]
fn a_compilers_judgment_after_his_hadith_cites_its_number() {
    let conn = open();
    let j = judgment(&conn, 187).unwrap().unwrap();
    assert_eq!(j.scholar_name.as_deref(), Some("الترمذي"));
    let r = &j.refs[0];
    assert_eq!(
        (
            r.node_id,
            r.book_title.as_deref(),
            r.part,
            r.page,
            r.hadith_number.as_deref()
        ),
        (
            101706,
            Some("جامع الترمذي"),
            Some(5),
            Some(247),
            Some("3185")
        )
    );
    assert_eq!(r.link_ids, [4034882]);
}

/// Every judgment has its scholar's name and one reference; its passage is an element of its source's text, of a tag
/// the viewer marks (PieceText's PASSAGE_TAGS).
#[test]
#[ignore = "needs a content.db"]
fn every_judgment_has_a_name_and_its_passage_in_its_source() {
    let conn = open();
    let ids: Vec<i64> = conn
        .prepare(
            "SELECT j.id FROM judgment j JOIN judgment_source s ON s.judgment_id = j.id ORDER BY s.service_node_id",
        )
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let total: i64 = conn
        .query_row("SELECT count(*) FROM judgment", [], |r| r.get(0))
        .unwrap();
    assert_eq!(ids.len() as i64, total, "one source row per judgment");
    let mut node = -1;
    let mut tags_of: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut by_tag: BTreeMap<String, usize> = BTreeMap::new();
    let (mut missing, mut numbered, mut marked_up) = (Vec::new(), 0, 0);
    for id in &ids {
        let j = judgment(&conn, *id).unwrap().unwrap();
        assert!(j.scholar_name.is_some(), "{id}");
        assert_eq!(j.refs.len(), 1, "{id}");
        if j.text.as_deref().unwrap_or("").contains('<') {
            marked_up += 1;
        }
        let r = &j.refs[0];
        assert!(
            r.part.is_some() && r.page.is_some() && r.book_title.is_some(),
            "{id}"
        );
        numbered += usize::from(r.hadith_number.is_some());
        if r.node_id != node {
            node = r.node_id;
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
        let [link] = r.link_ids[..] else {
            missing.push(*id);
            continue;
        };
        match tags_of.get(&link.to_string()) {
            None => missing.push(*id),
            Some(tags) => {
                let mut tags = tags.clone();
                tags.sort();
                tags.dedup();
                *by_tag.entry(tags.join("+")).or_default() += 1;
            }
        }
    }
    println!(
        "{} judgments, {numbered} citing a hadith's number, {marked_up} with markup in their text; their passage's \
         tags: {by_tag:?}; {} not in the text {:?}",
        ids.len(),
        missing.len(),
        &missing[..missing.len().min(10)]
    );
    assert_eq!(
        marked_up, 0,
        "the texts are plain: the panel shows them as such"
    );
    // 22 of Ibn Khuzayma's: the judgment is a word of another edition, in a footnote, with no element of its own
    assert!(missing.len() <= 22, "{missing:?}");
    // the passage is of a saying's tag but for 8, whose only element is a matn (marked as the matn a service text names
    // is, PieceText marking a matn when no saying of the text carries the link)
    let marked: usize = by_tag
        .iter()
        .filter(|(tags, _)| tags.split('+').any(|t| PASSAGE_TAGS.contains(&t)))
        .map(|(_, n)| n)
        .sum();
    assert!(
        marked + missing.len() + 8 >= ids.len(),
        "{marked} marked of {}",
        ids.len()
    );
}

/// A scholar's verdicts as the scholars' screen read them whole until December 2026: (hadith, judgment, verdict) in
/// the order of the hadith, a judgment tied to several hadiths once for each.
fn whole_list(conn: &rusqlite::Connection, scholar: i64) -> Vec<Verdict> {
    conn.prepare(
        "SELECT h.hadith_id, j.id, t(j.text) FROM judgment j JOIN judgment_hadith h ON h.judgment_id = j.id
         WHERE j.scholar_id = ?1 ORDER BY h.hadith_id, j.id",
    )
    .unwrap()
    .query_map([scholar], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
    .unwrap()
    .map(Result::unwrap)
    .collect()
}

/// A page of al-Daraqutni's 39,006 verdicts (the scholar with the most rows) is the slice of his whole list: the
/// first, the second, the last (6 rows), one past the end (none), with the total; filtered, every page together is
/// the whole list filtered, Abu Dawud 1's row (judgment 480389) among those «والصحيح حديث المغيرة» finds.
#[test]
#[ignore = "needs a content.db"]
fn a_scholars_verdicts_are_read_a_page_at_a_time_filter_included() {
    let conn = open();
    let all = whole_list(&conn, 12982);
    assert_eq!(all.len(), 39_006);
    let none = Needle::default();
    for (offset, len) in [
        (0, 20),
        (20, 20),
        (38_980, 20),
        (39_000, 6),
        (39_006, 0),
        (50_000, 0),
    ] {
        let page = verdicts_of_scholar(&conn, 12982, &none, offset, 20).unwrap();
        assert_eq!(page.total, all.len());
        assert_eq!(page.verdicts.len(), len, "offset {offset}");
        assert_eq!(
            page.verdicts[..],
            all[offset.min(all.len())..(offset + len).min(all.len())]
        );
    }
    for typed in [
        "والصحيح حديث المغيرة",
        "صحيح",
        "الصواب مرسل",
        "إبراهيم",
        "ضعيفٌ",
        "هريرة",
    ] {
        let needle = Needle::new(typed);
        let want: Vec<Verdict> = all
            .iter()
            .filter(|(_, _, t)| t.as_deref().is_some_and(|t| needle.finds(t)))
            .cloned()
            .collect();
        let mut got = Vec::new();
        let mut offset = 0;
        loop {
            let page = verdicts_of_scholar(&conn, 12982, &needle, offset, 1000).unwrap();
            assert_eq!(page.total, want.len(), "{typed}");
            if page.verdicts.is_empty() {
                break;
            }
            offset += page.verdicts.len();
            got.extend(page.verdicts);
        }
        assert_eq!(got, want, "{typed}");
        println!("{typed}: {} of {}", want.len(), all.len());
    }
    let found =
        verdicts_of_scholar(&conn, 12982, &Needle::new("والصحيح حديث المغيرة"), 0, 20).unwrap();
    assert!(
        found
            .verdicts
            .contains(&(89054, 480389, Some("والصحيح حديث المغيرة".into())))
    );
    let nothing =
        verdicts_of_scholar(&conn, 12982, &Needle::new("لا يوجد هذا القول"), 0, 20).unwrap();
    assert_eq!((nothing.total, nothing.verdicts.len()), (0, 0));
}

/// The server's filter of the verdicts finds what the window's own filter found (`filterable`/`filterBy` of
/// app/ui/src/arabic.ts, run here by node) in the verdicts of al-Daraqutni and al-Haythami for a few words: hamza,
/// harakat, ta marbuta and alef maqsura typed either way, several words, a blank between them of another kind.
#[test]
#[ignore = "needs a content.db and node"]
fn the_verdict_filter_finds_what_the_windows_filter_found() {
    let conn = open();
    let typed = [
        "والصحيح حديث المغيرة",
        "والصحيح  حديثُ\tالمغيره",
        "إبراهيم",
        "ابراهيم",
        "موسى",
        "موسي",
        "ضعيفٌ",
        "الصواب مرسل",
        "صحيح الإسناد",
        "هريرة",
        "حسن غريب",
    ];
    for scholar in [12982, 21589] {
        let texts: Vec<String> = conn
            .prepare("SELECT t(text) FROM judgment WHERE scholar_id = ?1 ORDER BY id")
            .unwrap()
            .query_map([scholar], |r| r.get::<_, Option<String>>(0))
            .unwrap()
            .map(|t| t.unwrap().unwrap_or_default())
            .collect();
        let windows = windows_filter(&texts, &typed);
        for (i, t) in typed.iter().enumerate() {
            let needle = Needle::new(t);
            let ours: Vec<usize> = (0..texts.len())
                .filter(|&k| needle.finds(&texts[k]))
                .collect();
            let mut windows = windows[i].clone();
            windows.sort_unstable();
            assert_eq!(ours, windows, "scholar {scholar}, «{t}»");
            println!(
                "scholar {scholar}, «{t}»: {} of {} judgments",
                ours.len(),
                texts.len()
            );
        }
    }
}
