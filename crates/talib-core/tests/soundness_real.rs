//! What the line under a hadith says of its soundness, on the real `content.db` (TALIB_CONTENT_DB): the cases the rules
//! were made on, and how many of the texts each kind of line covers.
//! Ignored by default: `cargo test -p talib-core --release --test soundness_real -- --ignored --nocapture`.
//! With TALIB_SOUNDNESS_OUT naming a file, every answer is written there, a line of JSON each, to read a sample of them
//! against the texts.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;

use talib_core::soundness::{Soundness, soundness};

fn open() -> rusqlite::Connection {
    let path = std::env::var("TALIB_CONTENT_DB").expect("TALIB_CONTENT_DB");
    talib_core::content::ContentDb::open(Path::new(&path))
        .unwrap()
        .into_connection()
}

fn of(id: i64) -> Soundness {
    soundness(&open(), &[id]).unwrap().pop().expect("a hadith")
}

/// The hadith of a book by its printed number: (node, book, number) of the origins.
fn origins(s: &Soundness) -> Vec<(i64, i64, &str)> {
    s.origins
        .iter()
        .map(|o| {
            (
                o.place.node_id,
                o.place.book_id,
                o.place.hadith_number.as_deref().unwrap_or(""),
            )
        })
        .collect()
}

fn rulings(s: &Soundness) -> Vec<(&str, &str)> {
    s.rulings
        .iter()
        .map(|r| (r.scholar_name.as_str(), r.text.as_str()))
        .collect()
}

#[test]
#[ignore = "needs a content.db"]
fn the_most_beloved_names_have_their_origin_in_muslim_2132() {
    // أبو داود 4949: the one judgment on it is on a route, and is only counted
    let abu_dawud = of(95777);
    assert_eq!(origins(&abu_dawud), [(18222, 2, "2132")]);
    assert_eq!(rulings(&abu_dawud), []);
    assert_eq!(abu_dawud.others_by.as_deref(), Some("الدارقطني"));
    assert!(!abu_dawud.in_sahih && abu_dawud.others > 0);
    // الترمذي 2833 and الحاكم 7814: their compilers' own words too
    let tirmidhi = of(101_201);
    assert_eq!(origins(&tirmidhi), [(18222, 2, "2132")]);
    assert_eq!(tirmidhi.rulings[0].scholar_name, "الترمذي");
    assert!(tirmidhi.rulings[0].text.contains("حسن غريب"));
    assert_eq!(tirmidhi.rulings[0].source.node_id, 101_201);
    let hakim = of(62221);
    assert_eq!(origins(&hakim), [(18222, 2, "2132")]);
    assert_eq!(hakim.rulings[0].scholar_name, "الحاكم");
    assert!(hakim.rulings[0].text.ends_with("ولم يخرجاه"));
    // مسلم 2132 itself
    let muslim = of(18222);
    assert!(muslim.in_sahih && muslim.origins.is_empty() && muslim.rulings.is_empty());
}

#[test]
#[ignore = "needs a content.db"]
fn a_text_joined_to_another_saying_has_no_origin() {
    let conn = open();
    let find = |book: i64, number: &str| -> i64 {
        conn.query_row(
            "SELECT h.node_id FROM hadith h JOIN node n ON n.id = h.node_id
             WHERE n.book_id = ?1 AND n.is_paragraph = 1 AND trim(h.numbering_print1) = ?2",
            rusqlite::params![book, number],
            |r| r.get(0),
        )
        .unwrap()
    };
    // عبد الرزاق 7905 with مسلم 1895, ابن خزيمة 1901 with مسلم 2749, الحميدي 317 with مسلم 364
    for (book, number) in [(16, "7905"), (11, "1901"), (20, "317")] {
        let s = of(find(book, number));
        assert_eq!(origins(&s), [], "{book} {number}");
    }
}

#[test]
#[ignore = "needs a content.db"]
fn a_ruling_tied_to_a_hadith_its_book_does_not_quote_is_only_counted() {
    // المعجم الكبير, raising the hands: «صححه ابن حبان» of مجمع الزوائد 3/286 is of the hadith of زمزم
    // النسائي «من نفس عن مسلم كربة»: «صححه ابن حزم» is of «من أقال مسلما»
    for id in [314_548, 82411] {
        let s = of(id);
        assert!(
            s.rulings.is_empty() && s.others > 0,
            "{id}: {:?}",
            s.rulings
        );
    }
}

#[test]
#[ignore = "needs a content.db"]
fn a_mention_and_the_introduction_of_muslim_are_not_of_the_sahih() {
    // البخاري 1498 «وقال الليث …», مسلم 5 in the introduction
    assert!(!of(2451).in_sahih);
    assert!(!of(11574).in_sahih);
    assert!(of(1930).in_sahih);
    // a heading has no answer
    assert_eq!(soundness(&open(), &[11557, 0]).unwrap(), []);
}

/// The texts of `ids` whose answer has no caution though no ruling against is shown.
fn unwarned(ids: &[i64]) -> Vec<i64> {
    ids.iter()
        .copied()
        .filter(|&id| of(id).objection.is_none())
        .collect()
}

#[test]
#[ignore = "needs a content.db"]
fn an_objection_among_the_counted_is_told() {
    // الحاكم 2314, 4131 and 4817 and الترمذي 1284 first: «صحيح» of theirs, with «منكر», «ضعف إسناده» … not shown
    let hidden = [52507, 54350, 55052, 98454, 96459, 324_394, 175_487, 102_336];
    assert_eq!(unwarned(&hidden), Vec::<i64>::new());
    // «والصحيح عن معتمر عن عبد الله» is of a route, and no criticism
    assert_eq!(of(95777).objection, None);
}

#[test]
#[ignore = "needs a content.db"]
fn a_bare_weak_word_of_another_saying_is_not_shown() {
    // «احتجم وهو محرم» with «ضعفه», said of «وهو صائم»; علي's words with «ضعيف», said of جابر's. The last has
    // ابن حجر's «وإسناده ضعيف», which is of it
    let ids = [37967, 29348, 234_654, 289_037];
    for id in ids {
        let s = of(id);
        let bare = |r: &&(&str, &str)| ["ضعيف", "ضعفه", "وضعفه"].contains(&r.1);
        assert_eq!(rulings(&s).iter().find(bare), None, "{id}");
    }
    assert_eq!(unwarned(&ids[..3]), Vec::<i64>::new());
}

fn kind(s: &Soundness) -> &'static str {
    let on_route = s.rulings.iter().any(|r| r.route.is_some());
    match () {
        () if s.in_sahih => "1 in a sahih",
        () if !s.origins.is_empty() && !s.rulings.is_empty() => "2+3 origin and a ruling",
        () if !s.origins.is_empty() => "2 origin",
        () if on_route => "4 a ruling on another route",
        () if !s.rulings.is_empty() => "3 a ruling",
        () if s.others > 0 => "5 sayings, no verdict",
        () => "6 nothing",
    }
}

#[test]
#[ignore = "needs a content.db"]
fn the_share_of_each_kind() {
    let ids: Vec<i64> = open()
        .prepare("SELECT h.node_id FROM hadith h JOIN node n ON n.id = h.node_id WHERE n.is_paragraph = 1 ORDER BY 1")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    let all: Vec<Soundness> = std::thread::scope(|scope| {
        let parts: Vec<_> = ids
            .chunks(ids.len().div_ceil(10))
            .map(|part| scope.spawn(move || soundness(&open(), part).unwrap()))
            .collect();
        parts.into_iter().flat_map(|p| p.join().unwrap()).collect()
    });
    assert_eq!(all.len(), ids.len());
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for s in &all {
        *counts.entry(kind(s)).or_default() += 1;
    }
    println!("{} texts: {counts:#?}", all.len());
    let cautions = all.iter().filter(|s| s.objection.is_some());
    println!("with a caution: {}", cautions.count());
    if let Ok(path) = std::env::var("TALIB_SOUNDNESS_OUT") {
        let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
        for s in &all {
            serde_json::to_writer(&mut out, s).unwrap();
            out.write_all(b"\n").unwrap();
        }
    }
    assert!(counts["2 origin"] > 20_000 && counts["3 a ruling"] > 10_000);
}
