//! The catalog views of the matn comparison screens (`CompareLengthSort`, `CompareMatchSort`, `CompareStrongSort`):
//! the hadiths compared with a master (in the comparison table of its book) that share a takhreej group with it.

use rusqlite::{Connection, OptionalExtension};

use super::{Args, Out, Row, Value};
use crate::{matn_comparison, nodes};

/// How the screen orders the compared hadiths.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Sort {
    /// Longest matn first.
    Length,
    /// Best match first, then the shortest matn.
    Match,
    /// The strongest book first.
    Strength,
}

pub(super) fn view(conn: &Connection, name: &str, args: &Args) -> Option<rusqlite::Result<Out>> {
    let sort = match name {
        "CompareLengthSort" => Sort::Length,
        "CompareMatchSort" => Sort::Match,
        "CompareStrongSort" => Sort::Strength,
        _ => return None,
    };
    Some(compared(conn, sort, args.p1?, args.table?).map(|rows| Out {
        total: rows.len(),
        rows,
    }))
}

fn compared(conn: &Connection, sort: Sort, master: i64, table: i64) -> rusqlite::Result<Vec<Row>> {
    if matn_comparison::book_of_master(conn, master)? != Some(table) {
        return Ok(Vec::new());
    }
    // the first takhreej row of each hadith that shares a group with the master: (matn length, row)
    let mut lengths: std::collections::HashMap<i64, (Option<i64>, i64)> =
        std::collections::HashMap::new();
    let mut stmt = conn.prepare(
        "SELECT t2.hadith_id, t2.matn_length, t2.seq FROM takhreej t2
         WHERE t2.group_id IN (SELECT group_id FROM takhreej WHERE hadith_id = ?1) ORDER BY t2.hadith_id, t2.seq",
    )?;
    for r in stmt.query_map([master], |r| {
        Ok((r.get::<_, i64>(0)?, r.get(1)?, r.get::<_, i64>(2)?))
    })? {
        let (h, len, seq) = r?;
        lengths.entry(h).or_insert((len, seq));
    }
    // the first comparison row of each slave: (sort, position)
    let mut sorts: std::collections::HashMap<i64, (Option<i64>, usize)> =
        std::collections::HashMap::new();
    for (i, c) in matn_comparison::comparisons(conn, master)?
        .into_iter()
        .enumerate()
    {
        if let Some(s) = c.slave {
            sorts.entry(s).or_insert((c.sort, i));
        }
    }
    struct Found {
        node: nodes::Node,
        length: Option<i64>,
        match_sort: Option<i64>,
        compare_row: usize,
        takhreej_row: i64,
        strength: Option<i64>,
    }
    let mut found = Vec::new();
    for (slave, (match_sort, compare_row)) in &sorts {
        let Some(&(length, takhreej_row)) = lengths.get(slave) else {
            continue;
        };
        let Some(node) = nodes::node(conn, *slave)? else {
            continue;
        };
        if node.hadith.is_none() {
            continue;
        }
        // a book without a strength sorts as none; a failing read is an error, not a wrong order
        let strength: Option<i64> = conn
            .prepare_cached("SELECT strength FROM book WHERE id = ?1")?
            .query_row([node.book_id], |r| r.get(0))
            .optional()?
            .flatten();
        found.push(Found {
            node,
            length,
            match_sort: *match_sort,
            compare_row: *compare_row,
            takhreej_row,
            strength,
        });
    }
    match sort {
        Sort::Length => found.sort_by(|a, b| {
            (b.length, b.node.id, b.compare_row, b.takhreej_row).cmp(&(
                a.length,
                a.node.id,
                a.compare_row,
                a.takhreej_row,
            ))
        }),
        Sort::Match => found.sort_by_key(|f| {
            (
                f.match_sort,
                f.length,
                f.node.id,
                f.compare_row,
                f.takhreej_row,
            )
        }),
        Sort::Strength => found.sort_by_key(|f| {
            (
                f.strength,
                f.node.book_id,
                f.node.id,
                f.compare_row,
                f.takhreej_row,
            )
        }),
    }
    Ok(found
        .into_iter()
        .map(|f| {
            let n = &f.node;
            let mut row = vec![
                Value::Int(n.id),
                Value::opt_text(n.content.clone()),
                Value::opt_text(n.book_title.clone()),
                Value::opt_text(n.tarf.clone()),
                n.hadith
                    .as_ref()
                    .map_or(Value::Null, |h| Value::opt_text(h.numbering_print1.clone())),
            ];
            if sort != Sort::Strength {
                row.push(Value::opt_text(n.content.clone()));
            }
            row
        })
        .collect())
}
