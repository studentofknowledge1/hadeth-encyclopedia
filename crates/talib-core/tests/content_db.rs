//! Task 4.1: opening `content.db` read-only, the SQL function `t(blob)`, and the ways a file can be wrong.

use std::path::{Path, PathBuf};

use rusqlite::{Connection, params};
use talib_core::content::{ContentDb, ContentError};
use talib_core::schema::Schema;
use talib_core::text::{Dictionary, TextCodec, dictionary_id};

fn samples() -> Vec<String> {
    (0..400)
        .map(|i| {
            format!(
                "حَدَّثَنَا أَبُو بَكْرٍ رقم {i} عَنْ رَسُولِ اللَّهِ صَلَّى اللَّهُ عَلَيْهِ وَسَلَّمَ قَالَ باب {}",
                i * 7
            )
        })
        .collect()
}

struct Fixture {
    _dir: tempfile::TempDir,
    path: PathBuf,
    first_text: String,
}

/// A small content.db: node 1 has a compressed `content` (dictionary) and `tarf` (no dictionary), node 2 has NULL
/// and an empty text.
fn fixture() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("content.db");
    let conn = Connection::open(&path).unwrap();
    conn.execute_batch("PRAGMA foreign_keys = OFF").unwrap();
    Schema::load().create(&conn).unwrap();
    let texts = samples();
    let dict = Dictionary::train(&texts, 4096).unwrap();
    let mut with = TextCodec::new(&dict).unwrap();
    let mut without = TextCodec::new(&Dictionary::from_bytes(Vec::new())).unwrap();
    conn.execute(
        "INSERT INTO _dict (tbl, col, version, sha256, bytes) VALUES ('node', 'content', 1, 'x', ?1), ('node', 'tarf', 1, 'y', ?2)",
        params![dict.as_bytes(), Vec::<u8>::new()],
    )
    .unwrap();
    let first_text = texts[0].clone();
    conn.execute(
        "INSERT INTO node (id, book_id, parent_id, sibling_ord, is_leaf, is_paragraph, content, tarf, part_num, page_num)
         VALUES (1, 1, 0, 1, 1, 1, ?1, ?2, 1, 1), (2, 1, 0, 2, 1, 1, NULL, ?3, 1, 2)",
        params![with.encode(&first_text).unwrap(), without.encode("عنوان").unwrap(), Vec::<u8>::new()],
    )
    .unwrap();
    drop(conn);
    Fixture {
        _dir: dir,
        path,
        first_text,
    }
}

fn open(path: &Path) -> Result<ContentDb, ContentError> {
    ContentDb::open(path)
}

#[test]
fn t_decompresses_text_with_and_without_a_dictionary() {
    let f = fixture();
    let db = open(&f.path).unwrap();
    let c = db.connection();
    let (content, tarf): (String, String) = c
        .query_row(
            "SELECT t(content), t(tarf) FROM node WHERE id = 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(content, f.first_text);
    assert_eq!(tarf, "عنوان");
}

#[test]
fn t_keeps_null_and_empty_apart() {
    let f = fixture();
    let db = open(&f.path).unwrap();
    let (content, tarf): (Option<String>, Option<String>) = db
        .connection()
        .query_row(
            "SELECT t(content), t(tarf) FROM node WHERE id = 2",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(content, None);
    assert_eq!(tarf, Some(String::new()));
}

#[test]
fn t_can_be_used_in_a_where_clause() {
    let f = fixture();
    let db = open(&f.path).unwrap();
    let n: i64 = db
        .connection()
        .query_row(
            "SELECT count(*) FROM node WHERE t(tarf) = 'عنوان'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(n, 1);
}

#[test]
fn the_database_is_read_only() {
    let f = fixture();
    let db = open(&f.path).unwrap();
    assert!(db.connection().execute("DELETE FROM node", []).is_err());
}

#[test]
fn a_missing_file_is_an_io_error() {
    let err = open(Path::new("/nonexistent/content.db")).unwrap_err();
    assert!(matches!(err, ContentError::Io { .. }), "{err}");
}

#[test]
fn a_file_that_is_not_a_database_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("content.db");
    std::fs::write(&path, b"this is not a sqlite file at all, just text").unwrap();
    assert!(matches!(open(&path).unwrap_err(), ContentError::Sqlite(_)));
}

#[test]
fn another_schema_version_is_refused() {
    let f = fixture();
    Connection::open(&f.path)
        .unwrap()
        .execute(
            "UPDATE _meta SET value = '99' WHERE key = 'schema_version'",
            [],
        )
        .unwrap();
    match open(&f.path).unwrap_err() {
        ContentError::SchemaVersion { found, .. } => assert_eq!(found, "99"),
        other => panic!("{other}"),
    }
}

#[test]
fn a_damaged_cell_is_an_error_not_wrong_text() {
    let f = fixture();
    let blob: Vec<u8> = Connection::open(&f.path)
        .unwrap()
        .query_row("SELECT content FROM node WHERE id = 1", [], |r| r.get(0))
        .unwrap();
    let mut damaged = blob.clone();
    let mid = damaged.len() / 2;
    damaged[mid] ^= 0x55;
    Connection::open(&f.path)
        .unwrap()
        .execute("UPDATE node SET content = ?1 WHERE id = 1", [damaged])
        .unwrap();
    let db = open(&f.path).unwrap();
    assert!(
        db.connection()
            .query_row("SELECT t(content) FROM node WHERE id = 1", [], |r| r
                .get::<_, String>(0))
            .is_err()
    );
}

#[test]
fn a_missing_dictionary_is_an_error() {
    let f = fixture();
    Connection::open(&f.path)
        .unwrap()
        .execute("DELETE FROM _dict WHERE col = 'content'", [])
        .unwrap();
    let db = open(&f.path).unwrap();
    let err = db
        .connection()
        .query_row("SELECT t(content) FROM node WHERE id = 1", [], |r| {
            r.get::<_, String>(0)
        })
        .unwrap_err();
    assert!(err.to_string().contains("no dictionary"), "{err}");
}

#[test]
fn trained_dictionaries_carry_distinct_ids() {
    let a = Dictionary::train(&samples(), 4096).unwrap();
    let other: Vec<String> = (0..400)
        .map(|i| format!("Name {i} الراوي ثقة {}", i * 3))
        .collect();
    let b = Dictionary::train(&other, 4096).unwrap();
    let (ia, ib) = (dictionary_id(a.as_bytes()), dictionary_id(b.as_bytes()));
    assert!(ia.is_some() && ib.is_some());
    assert_ne!(ia, ib);
}
