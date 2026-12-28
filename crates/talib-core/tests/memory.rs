//! The resident memory opening content.db and the search index adds, over the real data. A file of its own, so a
//! process of its own: RSS is the whole process's, and the word analyser, loaded once per process
//! ([`Model::shipped`](talib_core::morph::Model::shipped)), would not be counted had another test opened the search
//! before.
//!
//!   TALIB_CONTENT_DB=... TALIB_INDEX_DIR=... cargo test --release -p talib-core --test memory -- --ignored --nocapture
//! `TALIB_PERF_FACTOR` scales the bound.

use std::path::PathBuf;

use talib_core::content::ContentDb;
use talib_core::search;

fn factor() -> f64 {
    std::env::var("TALIB_PERF_FACTOR")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1.0)
}

/// The resident memory opening content.db and the search index may add. Measured: 481 MB, most of it the
/// index's files mapped and read (339 MB on disk), which RSS counts; the bound leaves room for growth of the data.
const MEMORY_MB: f64 = 600.0;

fn rss_mb() -> f64 {
    status_mb("VmRSS:")
}

/// A memory line of `/proc/self/status` in MB (`VmRSS:` now, `VmHWM:` the peak).
fn status_mb(field: &str) -> f64 {
    let s = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    s.lines()
        .find(|l| l.starts_with(field))
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|v| v.parse::<f64>().ok())
        .map_or(0.0, |kb| kb / 1024.0)
}

#[test]
#[ignore = "needs content.db and the index (TALIB_CONTENT_DB, TALIB_INDEX_DIR); Linux only"]
fn the_core_memory_after_opening_is_small() {
    let r0 = rss_mb();
    let db = ContentDb::open(&PathBuf::from(
        std::env::var("TALIB_CONTENT_DB").expect("TALIB_CONTENT_DB"),
    ))
    .unwrap();
    let r1 = rss_mb();
    let svc = search::SearchService::open(
        db.connection(),
        &PathBuf::from(std::env::var("TALIB_INDEX_DIR").expect("TALIB_INDEX_DIR")),
    )
    .unwrap();
    let r2 = rss_mb();
    println!(
        "rss: start {r0:.0} MB, content.db {r1:.0} MB, search service {r2:.0} MB, peak {:.0} MB",
        status_mb("VmHWM:")
    );
    drop(svc);
    // what opening adds: the content connection and the search service (its dictionary, row table and the analyser)
    let added = r2 - r0;
    assert!(
        added <= MEMORY_MB * factor(),
        "opening took {added:.0} MB, over {MEMORY_MB} MB"
    );
}
