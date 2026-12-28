//! What the catalog views share: reading a cell as a view's value, a list of ids, a query whose rows are counted
//! past a limit, and a list of ids written in one text.

use rusqlite::{Connection, ToSql};

use super::{Out, Row, Value};

/// An integer cell (NULL stays NULL).
pub(super) fn int(r: &rusqlite::Row<'_>, i: usize) -> rusqlite::Result<Value> {
    Ok(Value::opt_int(r.get(i)?))
}

/// A text cell (NULL stays NULL).
pub(super) fn text(r: &rusqlite::Row<'_>, i: usize) -> rusqlite::Result<Value> {
    Ok(Value::opt_text(r.get(i)?))
}

/// The first column of every row, as ids.
pub(super) fn ids(
    conn: &Connection,
    sql: &str,
    params: &[&dyn ToSql],
) -> rusqlite::Result<Vec<i64>> {
    conn.prepare(sql)?
        .query_map(params, |r| r.get(0))?
        .collect()
}

/// Runs a query, keeping at most `limit` rows and counting all of them.
pub(super) fn run(
    conn: &Connection,
    sql: &str,
    params: &[&dyn ToSql],
    limit: Option<usize>,
    f: impl Fn(&rusqlite::Row<'_>) -> rusqlite::Result<Row>,
) -> rusqlite::Result<Out> {
    let mut stmt = conn.prepare(sql)?;
    let mut it = stmt.query(params)?;
    let (mut rows, mut total) = (Vec::new(), 0);
    while let Some(r) = it.next()? {
        total += 1;
        if rows.len() < limit.unwrap_or(usize::MAX) {
            rows.push(f(r)?);
        }
    }
    Ok(Out { rows, total })
}

/// A list of ids in one text: each id between two spaces (` 1  2 `).
pub(super) fn wrapped(list: &[i64]) -> String {
    list.iter().map(|v| format!(" {v} ")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_is_written_with_a_space_on_each_side_of_every_id() {
        assert_eq!(wrapped(&[4677, 4494]), " 4677  4494 ");
        assert_eq!(wrapped(&[]), "");
    }

    #[test]
    fn a_limited_query_keeps_the_first_rows_and_counts_them_all() {
        let conn = Connection::open_in_memory().unwrap();
        let sql = "SELECT value FROM (SELECT 1 AS value UNION ALL SELECT 2 UNION ALL SELECT NULL) ORDER BY value";
        let o = run(&conn, sql, &[], Some(2), |r| Ok(vec![int(r, 0)?])).unwrap();
        assert_eq!(o.total, 3);
        assert_eq!(o.rows, vec![vec![Value::Null], vec![Value::Int(1)]]);
        assert_eq!(
            ids(&conn, "SELECT 5 UNION ALL SELECT 6", &[]).unwrap(),
            vec![5, 6]
        );
    }
}
