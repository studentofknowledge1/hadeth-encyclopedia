//! The schema of `content.db`, generated from the crate's `schema/schema.json` (edited by
//! hand: what each table and column holds is said there). The DDL is produced here, never written by hand.

use rusqlite::Connection;
use serde::Deserialize;

/// Version of the schema, stored in `_meta`.
pub const SCHEMA_VERSION: u32 = 6;

const SCHEMA_JSON: &str = include_str!("../schema/schema.json");

#[derive(Debug, Deserialize)]
pub struct Column {
    pub name: String,
    #[serde(rename = "type")]
    pub ty: String,
    pub meaning: String,
}

#[derive(Debug, Deserialize)]
pub struct Table {
    pub name: String,
    pub meaning: String,
    pub columns: Vec<Column>,
    pub pk: Vec<String>,
    pub indexes: Vec<Vec<String>>,
    pub fks: Vec<(String, String)>,
    pub without_rowid: bool,
}

#[derive(Debug, Deserialize)]
pub struct Query {
    pub purpose: String,
    pub sql: Vec<String>,
    pub index: String,
}

#[derive(Debug, Deserialize)]
pub struct Schema {
    pub version: u32,
    pub tables: Vec<Table>,
    pub queries: Vec<Query>,
}

impl Schema {
    /// The schema of `schema/schema.json`.
    pub fn load() -> Schema {
        serde_json::from_str(SCHEMA_JSON).expect("schema/schema.json is valid")
    }

    /// The `CREATE TABLE` and `CREATE INDEX` statements, one per line group, in table order.
    pub fn ddl(&self) -> String {
        let mut out = String::new();
        out.push_str(
            "CREATE TABLE _meta (key TEXT PRIMARY KEY, value TEXT NOT NULL) WITHOUT ROWID;\n\
             CREATE TABLE _dict (id INTEGER PRIMARY KEY, tbl TEXT NOT NULL, col TEXT NOT NULL, \
             version INTEGER NOT NULL, sha256 TEXT NOT NULL, bytes BLOB NOT NULL, UNIQUE (tbl, col, version));\n",
        );
        for t in &self.tables {
            out.push_str(&t.create_table());
            for ix in &t.indexes {
                out.push_str(&t.create_index(ix));
            }
        }
        out
    }

    /// Create every table and index in an open database and record the schema version.
    pub fn create(&self, conn: &Connection) -> rusqlite::Result<()> {
        conn.execute_batch(&self.ddl())?;
        conn.execute(
            "INSERT INTO _meta (key, value) VALUES ('schema_version', ?1)",
            [self.version.to_string()],
        )?;
        Ok(())
    }
}

fn sql_type(ty: &str) -> &'static str {
    match ty {
        "INTEGER" | "BOOL" => "INTEGER",
        "REAL" => "REAL",
        "TEXT" => "TEXT",
        "ZTEXT" | "BLOB" => "BLOB",
        other => panic!("unknown column type {other}"),
    }
}

fn quoted(name: &str) -> String {
    format!("\"{name}\"")
}

impl Table {
    fn create_table(&self) -> String {
        let single_id = self.pk.len() == 1 && !self.without_rowid;
        let mut lines: Vec<String> = Vec::new();
        for c in &self.columns {
            let mut line = format!("  {} {}", quoted(&c.name), sql_type(&c.ty));
            if single_id && self.pk[0] == c.name {
                assert_eq!(c.ty, "INTEGER", "{}.{}", self.name, c.name);
                line.push_str(" PRIMARY KEY");
            }
            lines.push(line);
        }
        if !single_id && !self.pk.is_empty() {
            let cols: Vec<String> = self.pk.iter().map(|c| quoted(c)).collect();
            lines.push(format!("  PRIMARY KEY ({})", cols.join(", ")));
        }
        for (col, target) in &self.fks {
            let (t, c) = target.split_once('(').expect("fk target is table(column)");
            lines.push(format!(
                "  FOREIGN KEY ({}) REFERENCES {}({})",
                quoted(col),
                quoted(t),
                quoted(c.trim_end_matches(')'))
            ));
        }
        let tail = if self.without_rowid {
            " WITHOUT ROWID"
        } else {
            ""
        };
        format!(
            "CREATE TABLE {} (\n{}\n){};\n",
            quoted(&self.name),
            lines.join(",\n"),
            tail
        )
    }

    fn create_index(&self, cols: &[String]) -> String {
        let quoted_cols: Vec<String> = cols.iter().map(|c| quoted(c)).collect();
        format!(
            "CREATE INDEX {} ON {} ({});\n",
            quoted(&format!("ix_{}_{}", self.name, cols.join("_"))),
            quoted(&self.name),
            quoted_cols.join(", ")
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `ContentDb::open` checks `SCHEMA_VERSION`; `Schema::create` writes `schema.json`'s version: they must agree.
    #[test]
    fn the_checked_version_is_the_written_one() {
        assert_eq!(Schema::load().version, SCHEMA_VERSION);
    }
}
