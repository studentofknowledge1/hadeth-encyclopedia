//! Task 2.2: golden DDL and the query plans of the screens' main queries.

#[path = "support/plans.rs"]
mod plans;

use plans::{full_scans, plan};
use rusqlite::Connection;
use talib_core::schema::Schema;

const GOLDEN: &str = "tests/golden/content-db-schema.sql";

fn created() -> Connection {
    let conn = Connection::open_in_memory().unwrap();
    Schema::load().create(&conn).unwrap();
    conn
}

#[test]
fn ddl_equals_the_golden_file() {
    let ddl = Schema::load().ddl();
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::write(GOLDEN, &ddl).unwrap();
    }
    let golden = std::fs::read_to_string(GOLDEN).expect("golden file (run with UPDATE_GOLDEN=1)");
    assert_eq!(ddl, golden);
}

#[test]
fn every_table_is_created_and_foreign_keys_resolve() {
    let conn = created();
    let schema = Schema::load();
    let n: i64 = conn
        .query_row("SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name NOT LIKE '\\_%' ESCAPE '\\'", [], |r| r.get(0))
        .unwrap();
    assert_eq!(n as usize, schema.tables.len());
    let version: String = conn
        .query_row(
            "SELECT value FROM _meta WHERE key = 'schema_version'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(version, Schema::load().version.to_string());
    // an empty database has no foreign-key violations; a dangling target table would error here
    let mut stmt = conn.prepare("PRAGMA foreign_key_check").unwrap();
    assert_eq!(stmt.query_map([], |_| Ok(())).unwrap().count(), 0);
    for t in &schema.tables {
        for (_, target) in &t.fks {
            let table = target.split('(').next().unwrap();
            assert!(
                schema.tables.iter().any(|x| x.name == table),
                "{}: fk to unknown table {table}",
                t.name
            );
        }
    }
}

/// The schema's copies of the main queries read no whole table, on an empty database
/// built from the schema: this runs in every check, with no data. The SQL the code runs is guarded by
/// talib-api's `query_plans_real.rs`, on the real content.db.
#[test]
fn main_queries_use_an_index_and_never_scan_a_table() {
    let conn = created();
    let mut bad = Vec::new();
    for q in &Schema::load().queries {
        for sql in &q.sql {
            for line in full_scans(&conn, sql, &plan(&conn, sql)) {
                bad.push(format!("{}: {line}", q.purpose));
            }
        }
    }
    assert!(bad.is_empty(), "full scans:\n{}", bad.join("\n"));
}

/// Queries allowed to sort a small result in memory (the rows of one master hadith).
const MAY_SORT: [&str; 1] = ["Matn comparison"];

#[test]
fn main_queries_do_not_sort_unless_listed() {
    let conn = created();
    for q in &Schema::load().queries {
        if MAY_SORT.contains(&q.purpose.as_str()) {
            continue;
        }
        for sql in &q.sql {
            let lines = plan(&conn, sql);
            assert!(
                !lines.iter().any(|l| l.contains("TEMP B-TREE")),
                "{}: {lines:?}",
                q.purpose
            );
        }
    }
}

#[test]
fn queries_with_the_expected_index_name_it() {
    let conn = created();
    let schema = Schema::load();
    let q = schema
        .queries
        .iter()
        .find(|q| q.purpose.starts_with("Chapters of a book"))
        .unwrap();
    let lines = plan(&conn, &q.sql[0]);
    assert!(
        lines.iter().any(|l| l.contains("ix_node_parent_id")),
        "{lines:?}"
    );
    assert!(
        !lines.iter().any(|l| l.contains("TEMP B-TREE")),
        "sort needed: {lines:?}"
    );
}
