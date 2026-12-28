//! The search over the real `content.db` and index (ignored: needs the data).
//!
//!   TALIB_CONTENT_DB=... TALIB_INDEX_DIR=... cargo test --release -p talib-core --test search_real -- --ignored --nocapture

use std::path::PathBuf;
use std::time::Instant;

use talib_core::search::{self, Combine, Mode, SearchRequest, SearchService};

fn service() -> SearchService {
    search::open(
        &PathBuf::from(std::env::var("TALIB_CONTENT_DB").expect("TALIB_CONTENT_DB")),
        &PathBuf::from(std::env::var("TALIB_INDEX_DIR").expect("TALIB_INDEX_DIR")),
    )
    .unwrap()
}

fn request(mode: Mode, combine: Combine, text: &str) -> SearchRequest {
    SearchRequest {
        mode,
        combine,
        misspell: false,
        text: text.into(),
        book_ids: None,
    }
}

/// The book filter on the largest answer (every leaf), with every book but one picked: best of 5.
#[test]
#[ignore = "needs content.db and the index (TALIB_CONTENT_DB, TALIB_INDEX_DIR); prints times"]
fn book_filter_times() {
    let svc = service();
    let all = svc
        .find(&request(Mode::Exact, Combine::Any, "*ل*"))
        .unwrap();
    let mut req = request(Mode::Exact, Combine::Any, "*ل*");
    let mut books: Vec<i64> = (1..=400).collect();
    books.retain(|&b| b != 8);
    req.book_ids = Some(books);
    let (mut plain, mut filtered) = (f64::MAX, f64::MAX);
    let mut kept = 0;
    for _ in 0..5 {
        let t0 = Instant::now();
        svc.find(&request(Mode::Exact, Combine::Any, "*ل*"))
            .unwrap();
        plain = plain.min(t0.elapsed().as_secs_f64() * 1000.0);
        let t0 = Instant::now();
        kept = svc.find(&req).unwrap().ids.len();
        filtered = filtered.min(t0.elapsed().as_secs_f64() * 1000.0);
    }
    println!(
        "book filter: {} hits, {kept} kept; without the filter {plain:.1} ms, with it {filtered:.1} ms",
        all.ids.len()
    );
    assert!(kept < all.ids.len());
}

/// A service book searched in its own texts: the first search (the book read), the next ones, in each mode; and a
/// hadith book by the index, as before. Fath al-Bari (34) and the largest service book, تاريخ الإسلام (57).
#[test]
#[ignore = "needs content.db and the index (TALIB_CONTENT_DB, TALIB_INDEX_DIR); prints times"]
fn service_book_times() {
    let db = talib_core::content::ContentDb::open(&PathBuf::from(
        std::env::var("TALIB_CONTENT_DB").expect("TALIB_CONTENT_DB"),
    ))
    .unwrap();
    let svc = service();
    let ms = |t: Instant| t.elapsed().as_secs_f64() * 1000.0;
    for book in [34, 57] {
        let t = Instant::now();
        let passages = search::book::read_passages(db.connection(), book).unwrap();
        let read = ms(t);
        let mut req = request(Mode::Exact, Combine::Any, "متروك");
        req.book_ids = Some(vec![book]);
        let t = Instant::now();
        let first = svc.find_in(db.connection(), &req).unwrap().ids.len();
        println!(
            "book {book}: {} passages (read alone {read:.0} ms); first search {:.0} ms, {first} hits",
            passages.len(),
            ms(t)
        );
        for (mode, combine, text) in [
            (Mode::Exact, Combine::Any, "متروك"),
            (Mode::SemiExact, Combine::Any, "متروك"),
            (Mode::Stem, Combine::Any, "متروك"),
            (Mode::Root, Combine::Any, "متروك"),
            (Mode::Root, Combine::Any, "قال"),
            (Mode::Exact, Combine::Phrase, "حدثنا عبد الله"),
            (Mode::Exact, Combine::Any, "*ل*"),
        ] {
            let mut req = request(mode, combine, text);
            req.book_ids = Some(vec![book]);
            let t = Instant::now();
            let n = svc.find_in(db.connection(), &req).unwrap().ids.len();
            println!("  {mode:?} {combine:?} {text}: {n} hits, {:.1} ms", ms(t));
        }
    }
    let mut req = request(Mode::Root, Combine::Any, "متروك");
    req.book_ids = Some(vec![1]);
    let t = Instant::now();
    let n = svc.find_in(db.connection(), &req).unwrap().ids.len();
    println!("hadith book 1, root متروك: {n} hits, {:.1} ms", ms(t));
}
