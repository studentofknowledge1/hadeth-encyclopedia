//! Whether a `content.db` is whole: its integrity, its foreign keys, its markup index as rebuilt from the texts and,
//! against another `content.db`, every table with the same rows.
//!
//! A table is hashed as a multiset: each row is hashed (SHA-256 of a canonical encoding, first 128 bits) and the
//! hashes are summed with wrapping arithmetic, so row order does not matter and repeated rows count. Equal sums mean
//! equal cells (NULL against empty included).

use std::collections::BTreeMap;
use std::path::Path;

use rusqlite::Connection;
use rusqlite::types::ValueRef;
use sha2::{Digest, Sha256};
use talib_core::content::ContentDb;
use thiserror::Error;

/// An error of the check: the file cannot be read; a table that differs is a result, not an error.
#[derive(Debug, Error)]
pub enum CheckError {
    #[error("sqlite: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("{0}")]
    Content(String),
}

/// The number of rows of a table and the wrapping sum of their 128-bit hashes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Sum {
    rows: u64,
    sum: u128,
}

impl Sum {
    fn add(&mut self, row: &[ValueRef<'_>]) {
        self.rows += 1;
        self.sum = self.sum.wrapping_add(row_hash(row));
    }
}

fn row_hash(row: &[ValueRef<'_>]) -> u128 {
    let mut h = Sha256::new();
    let mut bytes = |kind: u8, b: &[u8]| {
        h.update([kind]);
        h.update((b.len() as u64).to_le_bytes());
        h.update(b);
    };
    for v in row {
        match v {
            ValueRef::Null => bytes(0, &[]),
            ValueRef::Integer(i) => bytes(1, &i.to_le_bytes()),
            ValueRef::Real(r) => bytes(2, &r.to_bits().to_le_bytes()),
            ValueRef::Text(t) => bytes(3, t),
            ValueRef::Blob(b) => bytes(4, b),
        }
    }
    let d = h.finalize();
    u128::from_le_bytes(d[..16].try_into().expect("16 bytes"))
}

/// What [`check`] found.
#[derive(Debug)]
pub struct Report {
    pub integrity_check: String,
    pub foreign_key_violations: usize,
    /// Differences between the stored markup index (`markup_link`, `hadith_number`) and the one rebuilt from the
    /// markup of every node; empty when they are equal.
    pub markup_index_problems: Vec<String>,
    /// Against another file: how many tables were compared, and the names of those that differ.
    pub compared: Option<(usize, Vec<String>)>,
}

impl Report {
    /// The file whole, no foreign key broken, the markup index as rebuilt, no table different.
    #[must_use]
    pub fn ok(&self) -> bool {
        self.integrity_check == "ok"
            && self.foreign_key_violations == 0
            && self.markup_index_problems.is_empty()
            && self.compared.as_ref().is_none_or(|(_, d)| d.is_empty())
    }
}

fn open(path: &Path) -> Result<Connection, CheckError> {
    ContentDb::open(path)
        .map(ContentDb::into_connection)
        .map_err(|e| CheckError::Content(format!("{}: {e}", path.display())))
}

/// The rows and sum of every table of a file, by name.
fn sums(db: &Connection) -> Result<BTreeMap<String, Sum>, CheckError> {
    let names: Vec<String> = db
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite\\_%' ESCAPE '\\'")?
        .query_map([], |r| r.get(0))?
        .collect::<Result<_, _>>()?;
    let mut out = BTreeMap::new();
    for name in names {
        let mut stmt = db.prepare(&format!("SELECT * FROM \"{name}\""))?;
        let columns = stmt.column_count();
        let mut rows = stmt.query([])?;
        let mut sum = Sum::default();
        while let Some(r) = rows.next()? {
            let row: Vec<ValueRef<'_>> = (0..columns)
                .map(|i| r.get_ref(i))
                .collect::<Result<_, _>>()?;
            sum.add(&row);
        }
        out.insert(name, sum);
    }
    Ok(out)
}

/// The names of the tables that are not equal in the two, one missing on a side among them.
fn different(a: &BTreeMap<String, Sum>, b: &BTreeMap<String, Sum>) -> Vec<String> {
    let missing = b.keys().filter(|t| !a.contains_key(*t));
    a.iter()
        .filter(|(t, sum)| b.get(*t) != Some(sum))
        .map(|(t, _)| t)
        .chain(missing)
        .cloned()
        .collect()
}

/// Checks the `content.db` at `path`; with `against`, compares its tables with those of that file too.
///
/// # Errors
/// [`CheckError`] when a file cannot be read.
pub fn check(path: &Path, against: Option<&Path>) -> Result<Report, CheckError> {
    let db = open(path)?;
    let integrity_check: String = db.query_row("PRAGMA integrity_check", [], |r| r.get(0))?;
    let foreign_key_violations = db
        .prepare("PRAGMA foreign_key_check")?
        .query_map([], |_| Ok(()))?
        .count();
    let markup_index_problems =
        talib_core::markup_index::check(&db).map_err(|e| CheckError::Content(e.to_string()))?;
    let compared = match against {
        Some(other) => {
            let (a, b) = (sums(&db)?, sums(&open(other)?)?);
            Some((a.len(), different(&a, &b)))
        }
        None => None,
    };
    Ok(Report {
        integrity_check,
        foreign_key_violations,
        markup_index_problems,
        compared,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sum_of_row_hashes_ignores_order_and_counts_repeats() {
        let a = [ValueRef::Integer(1), ValueRef::Text(b"x")];
        let b = [ValueRef::Null, ValueRef::Text(b"")];
        let sum = |rows: &[&[ValueRef<'_>]]| {
            let mut s = Sum::default();
            for r in rows {
                s.add(r);
            }
            s
        };
        assert_eq!(sum(&[&a, &b]), sum(&[&b, &a]));
        assert_ne!(sum(&[&a, &b]), sum(&[&a, &a, &b]));
        assert_eq!(sum(&[&a, &a, &b]).rows, 3, "every row counted");
        // NULL, an empty text, an empty blob and 0 are four different cells
        let cells = [
            ValueRef::Null,
            ValueRef::Text(b""),
            ValueRef::Blob(b""),
            ValueRef::Integer(0),
        ];
        for (i, x) in cells.iter().enumerate() {
            for y in &cells[i + 1..] {
                assert_ne!(row_hash(&[*x]), row_hash(&[*y]), "{x:?} {y:?}");
            }
        }
        // the length is hashed: ("ab", "") is not ("a", "b")
        let t = ValueRef::Text;
        assert_ne!(row_hash(&[t(b"ab"), t(b"")]), row_hash(&[t(b"a"), t(b"b")]));
    }

    #[test]
    fn a_changed_cell_is_reported_even_with_the_same_number_of_rows() {
        let dir = tempfile::tempdir().unwrap();
        let (one, two) = (dir.path().join("one.db"), dir.path().join("two.db"));
        {
            let conn = Connection::open(&one).unwrap();
            talib_core::schema::Schema::load().create(&conn).unwrap();
            conn.execute_batch(
                "INSERT INTO author (id, name, short_name, death_year) VALUES (1, 'a', 'a', 100), (2, 'b', 'b', 200);",
            )
            .unwrap();
        }
        std::fs::copy(&one, &two).unwrap();
        let report = check(&one, Some(&two)).unwrap();
        assert!(report.ok(), "{report:?}");
        assert!(check(&one, None).unwrap().ok());
        // one cell of one column changed: the rows are as many, the table differs
        Connection::open(&two)
            .unwrap()
            .execute("UPDATE author SET death_year = 201 WHERE id = 2", [])
            .unwrap();
        let report = check(&one, Some(&two)).unwrap();
        assert_eq!(report.compared.as_ref().unwrap().1, ["author"]);
        assert!(!report.ok());
    }

    #[test]
    fn a_table_missing_on_one_side_is_a_difference() {
        let sums = |names: &[&str]| -> BTreeMap<String, Sum> {
            names
                .iter()
                .map(|n| ((*n).to_owned(), Sum::default()))
                .collect()
        };
        assert_eq!(different(&sums(&["a", "b"]), &sums(&["a"])), ["b"]);
        assert_eq!(different(&sums(&["a"]), &sums(&["a", "b"])), ["b"]);
        assert!(different(&sums(&["a"]), &sums(&["a"])).is_empty());
    }
}
