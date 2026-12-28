//! Performance in `talib-core`: a one-word search with the first 100 result rows (p95 ≤ 50 ms, max ≤ 200 ms) and a
//! narrator's hadiths from a teacher (≤ 50 ms the slowest link), over the real `content.db` and index; the memory
//! opening takes is in `tests/memory.rs`. Opening a hadith with its services is measured through the routes, in
//! talib-api's `tests/performance.rs`. The tests run one at a time ([`alone`]): each times what it does, not its
//! neighbours.
//!
//!   TALIB_CONTENT_DB=... TALIB_INDEX_DIR=... cargo test --release -p talib-core --test performance -- --ignored --nocapture
//! `TALIB_PERF_FACTOR` scales the limits (3 for a slow machine).

use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use talib_core::content::ContentDb;
use talib_core::narrators;
use talib_core::search::{self, Combine, Mode, SearchRequest};

/// Held for the whole of each test of this file, so no two run side by side: a timing taken while another test reads
/// the db is that test's time too (the link timing, in domain_real.rs before, failed so: 62 and 74 ms against 50, 24
/// ms alone).
fn alone() -> MutexGuard<'static, ()> {
    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
    ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner)
}

fn factor() -> f64 {
    std::env::var("TALIB_PERF_FACTOR")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1.0)
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    let i = ((sorted.len() as f64 * p).ceil() as usize).clamp(1, sorted.len()) - 1;
    sorted[i]
}

fn report(name: &str, ms: &mut [f64]) -> (f64, f64) {
    ms.sort_by(f64::total_cmp);
    let (p50, p95, max) = (percentile(ms, 0.5), percentile(ms, 0.95), ms[ms.len() - 1]);
    println!(
        "{name}: {} runs, p50 {p50:.2} ms, p95 {p95:.2} ms, max {max:.2} ms",
        ms.len()
    );
    (p95, max)
}

#[test]
#[ignore = "needs content.db and the index (TALIB_CONTENT_DB, TALIB_INDEX_DIR)"]
fn a_one_word_search_with_100_rows_is_fast() {
    let _alone = alone();
    let conn = ContentDb::open(&PathBuf::from(
        std::env::var("TALIB_CONTENT_DB").expect("TALIB_CONTENT_DB"),
    ))
    .unwrap();
    let svc = search::SearchService::open(
        conn.connection(),
        &PathBuf::from(std::env::var("TALIB_INDEX_DIR").expect("TALIB_INDEX_DIR")),
    )
    .unwrap();
    let csv = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../e2e/resources/data-driven-resources/search-modes.csv"
    ))
    .unwrap();
    let mut cases = Vec::new();
    for line in csv.lines().skip(1) {
        let f: Vec<&str> = line.split(',').collect();
        let mode = match f[2] {
            "exact" => Mode::Exact,
            "semiExact" => Mode::SemiExact,
            "stem" => Mode::Stem,
            _ => Mode::Root,
        };
        cases.push((f[1].to_owned(), mode, f[2].to_owned()));
    }
    assert!(cases.len() >= 800, "{} cases", cases.len());
    // warm the searcher and the file cache once: the target is for a program that is already running
    for (word, mode, _) in cases.iter().take(8) {
        svc.find(&SearchRequest {
            mode: *mode,
            combine: Combine::Any,
            misspell: false,
            text: word.clone(),
            book_ids: None,
        })
        .unwrap();
    }
    let mut by_mode: std::collections::BTreeMap<String, Vec<f64>> = Default::default();
    let mut all = Vec::new();
    for (word, mode, name) in &cases {
        let t0 = Instant::now();
        let found = svc
            .find(&SearchRequest {
                mode: *mode,
                combine: Combine::Any,
                misspell: false,
                text: word.clone(),
                book_ids: None,
            })
            .unwrap();
        let first: Vec<i64> = found.ids.iter().copied().take(100).collect();
        search::hits(conn.connection(), &first).unwrap();
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        by_mode.entry(name.clone()).or_default().push(ms);
        all.push(ms);
    }
    for (name, v) in &mut by_mode {
        report(&format!("search {name}"), v);
    }
    let (p95, max) = report("search, every mode", &mut all);
    assert!(p95 <= 50.0 * factor(), "p95 {p95:.2} ms over the target");
    assert!(max <= 200.0 * factor(), "max {max:.2} ms over the target");
}

#[test]
#[ignore = "needs content.db (TALIB_CONTENT_DB)"]
fn a_students_hadiths_from_a_teacher_are_read_within_50_ms() {
    // the links whose counts domain_real.rs checks (the 300 heaviest and every fiftieth), each read once; the 5
    // slowest read 3 times more and the best kept, as the routes' budgets are measured: the first read of a link
    // meets cold pages
    let _alone = alone();
    let conn = ContentDb::open(&PathBuf::from(
        std::env::var("TALIB_CONTENT_DB").expect("TALIB_CONTENT_DB"),
    ))
    .unwrap()
    .into_connection();
    let mut stmt = conn
        .prepare(
            "SELECT student_id, teacher_id FROM narrator_teacher
             WHERE rowid % 50 = 0 OR rowid IN (SELECT rowid FROM narrator_teacher ORDER BY hadiths_count DESC LIMIT 300)",
        )
        .unwrap();
    let links: Vec<(i64, i64)> = stmt
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert!(links.len() > 3000, "{} links", links.len());
    let read = |(student, teacher): (i64, i64)| {
        let t = Instant::now();
        narrators::hadiths_from(&conn, student, teacher).unwrap();
        t.elapsed()
    };
    let mut times: Vec<(Duration, (i64, i64))> = links.iter().map(|&l| (read(l), l)).collect();
    times.sort_unstable_by(|a, b| b.cmp(a));
    let (best, (student, teacher)) = times
        .iter()
        .take(5)
        .map(|&(_, l)| ((0..3).map(|_| read(l)).min().unwrap_or_default(), l))
        .max()
        .unwrap_or_default();
    println!(
        "{} links, the slowest {best:?} ({student} from {teacher}, best of 3)",
        links.len()
    );
    assert!(
        best <= Duration::from_secs_f64(0.05 * factor()),
        "{student} from {teacher}: {best:?}"
    );
}
