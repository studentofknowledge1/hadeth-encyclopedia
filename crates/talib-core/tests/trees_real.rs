//! The trees of المعاجم والفهارس on the real `content.db` (TALIB_CONTENT_DB).
//! Ignored by default: `cargo test -p talib-core --release --test trees_real -- --ignored --nocapture`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::Path;
use std::time::Instant;

use talib_core::filter::{Needle, fold};
use talib_core::lists::{CompoundTexts, compound_hadith};
use talib_core::tree_search::TreeNames;
use talib_core::trees::{Tree, children, subjects};

#[path = "support/window_filter.rs"]
mod window_filter;
use window_filter::windows_filter;

fn open() -> rusqlite::Connection {
    let path = std::env::var("TALIB_CONTENT_DB").expect("TALIB_CONTENT_DB");
    talib_core::content::ContentDb::open(Path::new(&path))
        .unwrap()
        .into_connection()
}

/// The first letter of an entry, a «و» or «ف» kept from its sentence and the article aside («والحارث», «الحارث»: ح).
fn begins_with(word: &str, letter: &str) -> bool {
    let w = fold(word);
    let joined = |w: &str| w.strip_prefix(['و', 'ف']).unwrap_or(w).to_owned();
    let bare = |w: &str| w.strip_prefix("ال").unwrap_or(w).to_owned();
    [w.clone(), joined(&w), bare(&w), bare(&joined(&w))]
        .iter()
        .any(|w| w.starts_with(letter))
}

/// Every heading letter of the two lexicons is the letter that what stands under it begins with, and no letter heads
/// two lists: the letter ت of معجم البلدان was written «ث».
#[test]
#[ignore = "needs a content.db"]
fn a_heading_letter_is_the_letter_of_what_stands_under_it() {
    let conn = open();
    let mut seen = 0;
    for (lexicon, top) in [(1, 1), (3, 0)] {
        let letters: Vec<_> = children(&conn, Tree::Lexicon(lexicon), top).unwrap();
        let mut heads: Vec<String> = Vec::new();
        for l in &letters {
            let label = fold(l.label.as_deref().unwrap_or(""));
            let letter: String = label.trim().chars().take(1).collect();
            let under = children(&conn, Tree::Lexicon(lexicon), l.id).unwrap();
            let same = under
                .iter()
                .filter(|w| begins_with(w.label.as_deref().unwrap_or(""), &letter))
                .count();
            assert!(
                same * 10 >= under.len() * 9,
                "lexicon {lexicon}, {} «{label}»: {same} of {} begin with it",
                l.id,
                under.len()
            );
            heads.push(letter);
            seen += 1;
        }
        let count = heads.len();
        heads.sort();
        heads.dedup();
        assert_eq!(
            heads.len(),
            count,
            "lexicon {lexicon}: a letter heads two lists"
        );
    }
    assert_eq!(seen, 56, "28 letters each");
}

/// The topics found for a few words, the closest first, are those the window's own filter finds, in its order
/// ([`Needle::rank`] is `ranker` of app/ui/src/arabic.ts, run here by node).
#[test]
#[ignore = "needs a content.db and node"]
fn the_closest_topics_are_the_ones_the_windows_filter_gives() {
    let conn = open();
    let titles: Vec<String> = subjects(&conn)
        .unwrap()
        .into_iter()
        .map(|(_, title, _)| title.unwrap_or_default())
        .collect();
    let typed = [
        "العلم",
        "فضل العلم",
        "العلم فضل",
        "الصلاه",
        "صلا",
        "بر الوالدين",
        "إيمان",
        "ابن",
        "ب",
    ];
    let windows = windows_filter(&titles, &typed);
    for (i, t) in typed.iter().enumerate() {
        let needle = Needle::new(t);
        let mut ours: Vec<(u8, usize)> = (0..titles.len())
            .filter_map(|k| Some((needle.rank(&fold(&titles[k]))?, k)))
            .collect();
        ours.sort_unstable();
        let ours: Vec<usize> = ours.into_iter().map(|(_, k)| k).collect();
        assert_eq!(ours, windows[i], "«{t}»");
        println!("«{t}»: {} of {} topics", ours.len(), titles.len());
    }
}

/// Every tree is searched to its last level, fast: the chains (797,473 items) are read once, then a word typed is
/// found in them in a few ms. What is found is where the tree has it: each item above is the parent of the next.
#[test]
#[ignore = "needs a content.db"]
fn a_word_is_found_in_every_level_of_each_tree() {
    let conn = open();
    let ms = |t: Instant| t.elapsed().as_secs_f64() * 1000.0;
    for (tree, typed, first, least) in [
        (Tree::Subject, "بر الوالدين", "بر الوالدين", 5),
        (Tree::Lexicon(1), "اوابد", "أوابد", 1),
        (Tree::Lexicon(3), "تبوك", "تبوك", 1),
        (Tree::Expressions, "المرسل الخفي", "المرسل الخفي", 1),
        (Tree::Controversy, "الوضوء", "الوضوء", 1),
        (Tree::Asaned, "ابو هريرة", "أبو هريرة", 1),
        (Tree::Asaned, "البيهقي", "البيهقي", 30_000),
        (Tree::Asaned, "ا", "", 100_000),
    ] {
        let t = Instant::now();
        let names = TreeNames::read(&conn, tree).unwrap();
        let read = ms(t);
        let t = Instant::now();
        let found = names.find(&conn, typed, 0, 50).unwrap();
        println!(
            "{tree:?} «{typed}»: {} found, read {read:.0} ms, found in {:.1} ms: {:?}",
            found.total,
            ms(t),
            found
                .hits
                .iter()
                .take(3)
                .map(|h| (
                    h.item.label.clone(),
                    h.above.iter().map(|a| a.label.clone()).collect::<Vec<_>>()
                ))
                .collect::<Vec<_>>()
        );
        assert!(found.total >= least, "{tree:?} «{typed}»: {}", found.total);
        assert!(
            found.hits[0]
                .item
                .label
                .as_deref()
                .unwrap_or("")
                .contains(first)
        );
        for h in &found.hits {
            let path: Vec<i64> = h.above.iter().map(|a| a.id).chain([h.item.id]).collect();
            for two in path.windows(2) {
                assert!(
                    children(&conn, tree, two[0])
                        .unwrap()
                        .iter()
                        .any(|c| c.id == two[1])
                );
            }
        }
    }
}

/// A word taken from a text is found as the index has it: the word it was found by is said.
#[test]
#[ignore = "needs a content.db"]
fn a_word_of_a_text_is_found_without_what_is_joined_to_it() {
    let conn = open();
    for (tree, typed, by, link) in [
        (Tree::Lexicon(1), "الجَعْظَرِيُّ", "جعظري", 2105),
        (Tree::Lexicon(1), "والجواظ", "جواظ", 2445),
        (Tree::Lexicon(3), "قباء", "قبا", 0),
    ] {
        let found = TreeNames::read(&conn, tree)
            .unwrap()
            .find(&conn, typed, 0, 5)
            .unwrap();
        assert_eq!(found.found_as.as_deref(), Some(by), "{typed}");
        println!("{typed}: {:?}", found.hits[0]);
        if link > 0 {
            assert_eq!(found.hits[0].item.link_id, Some(link), "{typed}");
        }
    }
}

/// The hadiths of المتون المجمعة are found by their words and by their book.
#[test]
#[ignore = "needs a content.db"]
fn a_compound_matn_is_found_by_its_words() {
    let conn = open();
    let t = Instant::now();
    let texts = CompoundTexts::read(&conn).unwrap();
    println!("read in {:?}", t.elapsed());
    assert_eq!(texts.find(""), compound_hadith(&conn).unwrap());
    let all = texts.find("").len();
    for typed in ["الاعمال بالني", "البخاري", "صل", "صحيح مسلم الجنه"]
    {
        let t = Instant::now();
        let found = texts.find(typed);
        println!("«{typed}»: {} of {all} in {:?}", found.len(), t.elapsed());
        assert!(found.len() < all, "«{typed}»");
    }
}
