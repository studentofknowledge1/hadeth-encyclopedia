//! Test support: the query plan of a statement and the full table scans in it, for the query-plan guards
//! (`schema_ddl.rs` over the schema's copies of the main queries, talib-api's `query_plans_real.rs` over the SQL the
//! routes run).

use std::collections::HashSet;

use rusqlite::Connection;

/// The plan lines of `EXPLAIN QUERY PLAN sql` (the `detail` column), every parameter bound to 1.
pub fn plan(conn: &Connection, sql: &str) -> Vec<String> {
    let mut stmt = conn
        .prepare(&format!("EXPLAIN QUERY PLAN {sql}"))
        .unwrap_or_else(|e| panic!("{e}: {sql}"));
    let params: Vec<i64> = vec![1; stmt.parameter_count()];
    stmt.query_map(rusqlite::params_from_iter(params), |r| {
        r.get::<_, String>(3)
    })
    .unwrap()
    .map(Result::unwrap)
    .collect()
}

/// The lines of the plan of `sql` that read a whole table: a `SCAN` of a table or of an alias `sql` gives a table
/// (`node n`, `node AS n`; the plan names a table by its alias). A `SCAN` of anything else is not one: a CTE or subquery
/// the plan builds itself (as a recursive CTE's working set, under its name or an alias), a constant row, a virtual
/// table. A `SCAN t USING [COVERING] INDEX i` reads the whole index and counts as a full scan too.
pub fn full_scans<'a>(conn: &Connection, sql: &str, lines: &'a [String]) -> Vec<&'a str> {
    let tables: HashSet<String> = conn
        .prepare("SELECT lower(name) FROM sqlite_master WHERE type = 'table'")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let words: Vec<String> = sql
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect();
    let mut scanned = tables.clone();
    for (i, w) in words.iter().enumerate() {
        if tables.contains(w) {
            // the word after a table is its alias, or a keyword no plan line names
            let alias = match words.get(i + 1) {
                Some(next) if next == "as" => words.get(i + 2),
                next => next,
            };
            scanned.extend(alias.cloned());
        }
    }
    lines
        .iter()
        .map(String::as_str)
        .filter(|l| {
            l.strip_prefix("SCAN ").is_some_and(|rest| {
                let name = rest.split_whitespace().next().unwrap_or_default();
                !rest.contains(" VIRTUAL TABLE") && scanned.contains(&name.to_lowercase())
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn conn() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE node (id INTEGER PRIMARY KEY, parent_id INTEGER, x TEXT);
             CREATE INDEX ix_node_parent_id ON node (parent_id);",
        )
        .unwrap();
        conn
    }

    fn scans(sql: &str) -> Vec<String> {
        let conn = conn();
        full_scans(&conn, sql, &plan(&conn, sql))
            .into_iter()
            .map(str::to_owned)
            .collect()
    }

    #[test]
    fn a_scan_of_a_table_counts_with_or_without_an_alias() {
        assert_eq!(scans("SELECT * FROM node WHERE x = ?"), ["SCAN node"]);
        assert_eq!(scans("SELECT * FROM node n WHERE n.x = ?"), ["SCAN n"]);
        assert_eq!(
            scans("SELECT * FROM \"node\" AS n WHERE n.x = ?"),
            ["SCAN n"]
        );
    }

    #[test]
    fn a_scan_of_a_whole_index_counts() {
        assert_eq!(scans("SELECT parent_id FROM node").len(), 1);
    }

    #[test]
    fn searches_and_built_sets_do_not_count() {
        assert!(scans("SELECT * FROM node WHERE id = ?").is_empty());
        assert!(scans("SELECT * FROM node n WHERE n.parent_id = ?").is_empty());
        // the working set of a recursive CTE, a constant row, a virtual table
        assert!(scans(
            "WITH RECURSIVE up(id) AS (SELECT ?1 UNION ALL SELECT n.parent_id FROM node n JOIN up ON n.id = up.id)
             SELECT id FROM up"
        )
        .is_empty());
        // the working set under an alias, as `under u`
        assert!(
            scans(
                "WITH RECURSIVE under(id) AS (SELECT id FROM node WHERE id = ?1
               UNION SELECT s.id FROM node s JOIN under u ON s.parent_id = u.id)
             SELECT x FROM node WHERE id IN (SELECT id FROM under)"
            )
            .is_empty()
        );
        assert!(scans("SELECT n.* FROM json_each(?) j JOIN node n ON n.id = j.value").is_empty());
    }

    #[test]
    fn a_table_scanned_inside_a_built_set_still_counts() {
        assert_eq!(
            scans("SELECT * FROM (SELECT x, count(*) c FROM node GROUP BY x) s WHERE c > 1"),
            ["SCAN node"]
        );
    }
}
