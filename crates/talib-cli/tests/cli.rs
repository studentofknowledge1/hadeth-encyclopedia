//! The talib-cli binary as a person runs it: its output, its stderr and its exit status.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::Path;
use std::process::{Command, Output};

fn talib(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_talib-cli"))
        .args(args)
        .output()
        .unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

// an answer on stdout and exit status 0; a usage error the usage on stderr and 2; a failure 1
#[test]
fn the_exit_status_says_answered_misused_or_failed() {
    let out = talib(&["get", "/v1/user/categories"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert_eq!(text(&out.stdout).trim(), "[]");

    let out = talib(&["nope"]);
    assert_eq!(out.status.code(), Some(2));
    let err = text(&out.stderr);
    assert!(
        err.contains("unknown command nope") && err.contains("usage:"),
        "{err}"
    );

    let tmp = tempfile::TempDir::new().unwrap();
    let missing = tmp.path().join("none");
    let out = talib(&[
        "build",
        "--packed",
        missing.to_str().unwrap(),
        "--out",
        tmp.path().join("out").to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        text(&out.stderr).starts_with("build failed: "),
        "{}",
        text(&out.stderr)
    );
}

/// Packed data of a content.db with one book and an empty index folder, in `dir`.
fn packed_data(dir: &Path) -> std::path::PathBuf {
    let src = dir.join("src");
    std::fs::create_dir_all(src.join("index")).unwrap();
    let db = src.join("content.db");
    let conn = rusqlite::Connection::open(&db).unwrap();
    talib_core::schema::Schema::load().create(&conn).unwrap();
    conn.execute_batch("INSERT INTO author (id, name) VALUES (1, 'a'); INSERT INTO book (id, title, author_id) VALUES (1, 'كتاب', 1);")
        .unwrap();
    drop(conn);
    let packed = dir.join("packed");
    talib_core::data::pack(&db, &src.join("index"), &packed, 3, 0).unwrap();
    packed
}

// the build names each of its steps once on stderr, as it comes to it, however often it reports its progress
#[test]
fn the_build_names_each_step_once_on_stderr() {
    let tmp = tempfile::TempDir::new().unwrap();
    let packed = packed_data(tmp.path());
    let out_dir = tmp.path().join("content");
    let out = talib(&[
        "build",
        "--packed",
        packed.to_str().unwrap(),
        "--out",
        out_dir.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert_eq!(
        text(&out.stderr).lines().collect::<Vec<_>>(),
        ["Content", "Indexes", "Search", "Check"]
    );
    assert_eq!(
        text(&out.stdout).trim(),
        format!("built {}", out_dir.display())
    );
}
