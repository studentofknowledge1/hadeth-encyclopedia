//! The words marked in the texts a search found, over the real `content.db` and index (ignored: needs the data).
//!
//!   TALIB_CONTENT_DB=... TALIB_INDEX_DIR=... cargo test --release -p talib-core --test marks_real -- --ignored --nocapture

use std::collections::{BTreeMap, HashSet};
use std::path::PathBuf;
use std::time::Instant;

use talib_core::content::ContentDb;
use talib_core::nodes::texts_by_ids;
use talib_core::search::lexical::letters_and_marks;
use talib_core::search::{self, Combine, Mark, Mode, SearchRequest, SearchService};

const PHRASES: [&str; 14] = [
    "النظافة من الإيمان",
    "إلى",
    "احب الاسماء الى الله",
    "الصلاة",
    "بر الوالدين",
    "الطهور شطر الايمان",
    "إنما الأعمال بالنيات",
    "كتب",
    "يكذب",
    "رحمة",
    "قال رسول الله",
    "الوضوء",
    "قال رسول الله صلى الله عليه وسلم",
    "المومن",
];

const ROWS_WITHOUT_ROOT: usize = 3;

fn service() -> (ContentDb, SearchService) {
    let path = |k: &str| PathBuf::from(std::env::var(k).unwrap_or_else(|_| panic!("{k}")));
    let db = path("TALIB_CONTENT_DB");
    let service = search::open(&db, &path("TALIB_INDEX_DIR")).unwrap();
    (ContentDb::open(&db).unwrap(), service)
}

/// The words marked, as written.
fn words(content: &str, marks: &[Mark]) -> Vec<String> {
    let units: Vec<u16> = content.encode_utf16().collect();
    marks
        .iter()
        .map(|m| String::from_utf16(&units[m.start..m.end]).unwrap())
        .collect()
}

/// Every text of the first page of hits has a word marked, and every word marked is one the search matches: it is the
/// word asked, or each text that has it is found by a search of the word asked alone, in the same mode (the engine's own
/// answer, by its lists of rows, which the marks do not read). A few rows of the index lack a root that their words have
/// (one text of 1,875 with «إِلَيْكَ»), so up to [`ROWS_WITHOUT_ROOT`] texts may be missed.
#[test]
#[ignore = "needs content.db and the index (TALIB_CONTENT_DB, TALIB_INDEX_DIR); prints counts and times"]
fn every_hit_has_a_word_marked_and_every_word_marked_is_matched() {
    let (db, svc) = service();
    let conn = db.connection();
    let sets = [
        (Mode::Exact, Combine::Nearest, true),
        (Mode::SemiExact, Combine::Nearest, true),
        (Mode::Stem, Combine::Nearest, true),
        (Mode::Root, Combine::Nearest, true),
        (Mode::Exact, Combine::Any, false),
        (Mode::Stem, Combine::Phrase, false),
        (Mode::Root, Combine::All, true),
    ];
    let mut wrong = Vec::new();
    let mut bare = Vec::new();
    for (mode, combine, misspell) in sets {
        let ask = |text: &str, combine| SearchRequest {
            mode,
            combine,
            misspell,
            text: text.into(),
            book_ids: None,
        };
        let (mut hits, mut marked, mut slowest) = (0, 0, 0.0_f64);
        for phrase in PHRASES {
            let req = ask(phrase, combine);
            let ids = svc.find_in(conn, &req).unwrap().ids;
            let page: Vec<i64> = ids.into_iter().take(20).collect();
            let texts = texts_by_ids(conn, &page).unwrap();
            let t = Instant::now();
            let marks = svc.marks(conn, std::slice::from_ref(&req), &texts).unwrap();
            slowest = slowest.max(t.elapsed().as_secs_f64() * 1000.0);
            let asked: Vec<&str> = phrase.split(' ').collect();
            let mut forms: BTreeMap<(usize, String), i64> = BTreeMap::new();
            for (text, marks) in texts.iter().zip(&marks) {
                hits += 1;
                marked += marks.len();
                if marks.is_empty() {
                    bare.push(format!("{mode:?} {combine:?} «{phrase}» {}", text.card.id));
                }
                let content = text.content.as_deref().unwrap_or_default();
                for (w, m) in words(content, marks).into_iter().zip(marks) {
                    forms.insert((m.word, w), text.card.id);
                }
            }
            let letters = |w: &str| letters_and_marks(&w.replace(['أ', 'إ', 'آ'], "ا")).letters;
            for ((k, word), node) in forms {
                if letters(&word) == letters(asked[k]) {
                    continue; // the word asked itself
                }
                let found: HashSet<i64> = svc
                    .matching_in(conn, &ask(asked[k], Combine::Any))
                    .unwrap()
                    .into_iter()
                    .collect();
                let nearest: HashSet<i64> = svc
                    .find_in(conn, &ask(asked[k], Combine::Nearest))
                    .unwrap()
                    .ids
                    .into_iter()
                    .collect();
                let has = SearchRequest {
                    mode: Mode::Exact,
                    combine: Combine::Any,
                    misspell: false,
                    text: word.clone(),
                    book_ids: None,
                };
                let missed = svc
                    .find_in(conn, &has)
                    .unwrap()
                    .ids
                    .iter()
                    .filter(|&id| !found.contains(id) && !nearest.contains(id))
                    .count();
                if missed > ROWS_WITHOUT_ROOT {
                    wrong.push(format!(
                        "{mode:?} {combine:?} «{}»: {word} ({node}), {missed} texts with it are not found",
                        asked[k]
                    ));
                }
            }
        }
        println!(
            "{mode:?} {combine:?} misspell {misspell}: {hits} hits, {marked} words marked, a page at most {slowest:.1} ms"
        );
    }
    println!("hits without a mark: {}", bare.len());
    bare.iter().for_each(|b| println!("  {b}"));
    println!("words marked that are not matched: {}", wrong.len());
    wrong.iter().for_each(|w| println!("  {w}"));
    assert!(bare.is_empty() && wrong.is_empty());
}
