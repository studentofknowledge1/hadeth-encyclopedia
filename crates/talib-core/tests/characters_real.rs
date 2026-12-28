//! Every character of a real `content.db`'s text (TALIB_CONTENT_DB) is in `app/ui/src/fonts/characters.txt`, the list the
//! app's font test (app/ui/src/fonts.spec.ts) checks against the bundled fonts: so a character the fonts lack cannot reach
//! the screen unnoticed. TALIB_WRITE_CHARACTERS=1 writes the list instead. Ignored by default (about a minute):
//! `cargo test -p talib-core --release --test characters_real -- --ignored --nocapture`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use rusqlite::{Connection, OpenFlags};
use talib_core::{content::register_text_function, schema::Schema};

const LIST: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../app/ui/src/fonts/characters.txt"
);

/// A line of the list: `U+0627 ا  table.column` (the first place found, for the record).
fn line(c: char, at: &str) -> String {
    format!("U+{:04X} {c} {at}", c as u32)
}

fn listed() -> BTreeSet<char> {
    std::fs::read_to_string(LIST)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| {
            l.strip_prefix("U+")?
                .split(' ')
                .next()
                .and_then(|h| u32::from_str_radix(h, 16).ok())
        })
        .filter_map(char::from_u32)
        .collect()
}

#[test]
#[ignore = "needs a content.db"]
fn every_character_of_the_text_is_in_the_fonts_list() {
    let path = std::env::var("TALIB_CONTENT_DB").expect("TALIB_CONTENT_DB");
    let conn =
        Connection::open_with_flags(Path::new(&path), OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    register_text_function(&conn).unwrap();
    let mut found: BTreeMap<char, String> = BTreeMap::new();
    // the invisible format characters (U+200C to U+200F): how often, and one context of each, printed for the record
    let mut format: BTreeMap<char, (usize, String)> = BTreeMap::new();
    for table in Schema::load().tables {
        for col in table
            .columns
            .iter()
            .filter(|c| c.ty == "TEXT" || c.ty == "ZTEXT")
        {
            let value = if col.ty == "ZTEXT" {
                format!("t(\"{}\")", col.name)
            } else {
                format!("\"{}\"", col.name)
            };
            let sql = format!(
                "SELECT {value} FROM \"{}\" WHERE \"{}\" IS NOT NULL",
                table.name, col.name
            );
            let mut stmt = conn.prepare(&sql).unwrap();
            let mut rows = stmt.query([]).unwrap();
            while let Some(row) = rows.next().unwrap() {
                let Ok(Some(text)) = row.get::<_, Option<String>>(0) else {
                    continue;
                };
                for c in text.chars().filter(|&c| c > '\u{7f}') {
                    found
                        .entry(c)
                        .or_insert_with(|| format!("{}.{}", table.name, col.name));
                }
                for (i, c) in text
                    .char_indices()
                    .filter(|(_, c)| ('\u{200c}'..='\u{200f}').contains(c))
                {
                    let e = format.entry(c).or_insert_with(|| (0, String::new()));
                    e.0 += 1;
                    if e.1.is_empty() {
                        let from = text[..i].char_indices().rev().nth(12).map_or(0, |(j, _)| j);
                        let to = text[i..]
                            .char_indices()
                            .nth(12)
                            .map_or(text.len(), |(j, _)| i + j);
                        e.1 = format!("{}.{}: {:?}", table.name, col.name, &text[from..to]);
                    }
                }
            }
        }
    }
    for (c, (n, at)) in &format {
        println!("U+{:04X}: {n} times; {at}", *c as u32);
    }
    if std::env::var_os("TALIB_WRITE_CHARACTERS").is_some() {
        let text: String = found.iter().map(|(&c, at)| line(c, at) + "\n").collect();
        std::fs::write(LIST, text).unwrap();
        println!("{} characters written to {LIST}", found.len());
        return;
    }
    let known = listed();
    let missing: Vec<String> = found
        .iter()
        .filter(|(c, _)| !known.contains(c))
        .map(|(&c, at)| line(c, at))
        .collect();
    assert!(
        missing.is_empty(),
        "not in {LIST} (rerun with TALIB_WRITE_CHARACTERS=1):\n{}",
        missing.join("\n")
    );
}
