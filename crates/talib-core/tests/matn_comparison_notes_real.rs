//! The notes of «مقارنة متون» on the real `content.db` (TALIB_CONTENT_DB): how each compared hadith's text stands to the
//! master's, the shapes the panel draws (a blank note, a hadith compared twice with another note, the master compared
//! with itself).
//! Ignored by default: `cargo test -p talib-core --release --test matn_comparison_notes_real -- --ignored --nocapture`.

use std::collections::HashMap;
use std::path::Path;

use talib_core::matn_comparison::{comparisons, pairs};

fn open() -> rusqlite::Connection {
    let path = std::env::var("TALIB_CONTENT_DB").expect("TALIB_CONTENT_DB");
    talib_core::content::ContentDb::open(Path::new(&path))
        .unwrap()
        .into_connection()
}

/// Abu Dawud 1 (node 89054): 12293 «بمعناه مطولا.», 12291 «من غير ذكر هذا اللفظ.» first.
#[test]
#[ignore = "needs a content.db"]
fn abu_dawud_1_s_first_comparisons_carry_their_notes() {
    let conn = open();
    let got: Vec<_> = comparisons(&conn, 89054)
        .unwrap()
        .into_iter()
        .take(3)
        .map(|c| (c.slave, c.note))
        .collect();
    assert_eq!(
        got,
        [
            (Some(12293), Some("بمعناه مطولا.".to_owned())),
            (Some(12291), Some("من غير ذكر هذا اللفظ.".to_owned())),
            (Some(12289), Some("من غير ذكر هذا اللفظ.".to_owned())),
        ]
    );
}

/// Over every pair: each note is one of the 53, none long, one blank; how many pairs are blank, repeat a hadith of
/// their list with another note, or compare the master with itself.
#[test]
#[ignore = "needs a content.db"]
fn the_notes_shapes() {
    let conn = open();
    let notes: HashMap<i64, String> = conn
        .prepare("SELECT id, text FROM matn_comparison_note")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(notes.len(), 53);
    assert_eq!(notes.values().map(|t| t.chars().count()).max(), Some(21));
    let blank: Vec<i64> = notes
        .iter()
        .filter(|(_, t)| t.trim().is_empty())
        .map(|(id, _)| *id)
        .collect();
    assert_eq!(blank, [1]);
    let masters: Vec<i64> = conn
        .prepare("SELECT master_id FROM matn_comparison")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let (mut all, mut blanks, mut other_note, mut itself) = (0, 0, 0, 0);
    for m in masters {
        let mut first: HashMap<i64, Option<i64>> = HashMap::new();
        for p in pairs(&conn, m).unwrap() {
            all += 1;
            let note = p.note.expect("every pair has a note");
            assert!(notes.contains_key(&note), "note {note}");
            if note == 1 {
                blanks += 1;
            }
            let slave = p.slave.expect("every pair has its hadith");
            if slave == m {
                itself += 1;
            }
            match first.get(&slave) {
                None => {
                    first.insert(slave, p.note);
                }
                Some(n) if *n != p.note => other_note += 1,
                Some(_) => {}
            }
        }
    }
    println!(
        "{all} pairs: {blanks} blank, {other_note} repeating a hadith with another note, {itself} the master's own"
    );
    assert_eq!(
        (all, blanks, other_note, itself),
        (8_028_203, 111_135, 55_945, 1_696)
    );
}
