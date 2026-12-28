//! The catalog of views, by name (`GET /v1/views/{name}`): one function per view, each returning the view's columns
//! as text, integers and booleans, so a result can be compared by digest with the expected one.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::Connection;

use crate::markup_index;

mod compare;
mod critics;
mod lists;
mod nodes;
mod people;
mod sql;

/// A value of a view's row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Null,
    Int(i64),
    Bool(bool),
    Text(String),
}

impl Value {
    #[must_use]
    pub fn int(v: i64) -> Self {
        Self::Int(v)
    }

    #[must_use]
    pub fn opt_int(v: Option<i64>) -> Self {
        v.map_or(Self::Null, Self::Int)
    }

    #[must_use]
    pub fn opt_bool(v: Option<bool>) -> Self {
        v.map_or(Self::Null, Self::Bool)
    }

    #[must_use]
    pub fn text(v: impl Into<String>) -> Self {
        Self::Text(v.into())
    }

    #[must_use]
    pub fn opt_text(v: Option<String>) -> Self {
        v.map_or(Self::Null, Self::Text)
    }
}

/// A row of a view.
pub type Row = Vec<Value>;

/// The node tables a markup search runs over: the hadith texts or the service-book texts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// The nodes that have a `hadith` row.
    Hadith,
    /// The other nodes.
    Services,
}

impl Source {
    fn holds(self, is_hadith: bool) -> bool {
        (self == Self::Hadith) == is_hadith
    }
}

/// The nodes of `source` carrying an element `<tag ربط="value">` whose attribute is exactly `value` (the whole
/// text is compared: `" 53 "` and `"51 56"` do not match `"53"`), ascending. The indexed tags with a numeric
/// value are read from the index; any other search reads the texts of the table.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails; a text that is not well-formed markup is reported as a conversion failure.
pub fn attribute_nodes(
    conn: &Connection,
    source: Source,
    tag: &str,
    value: &str,
) -> rusqlite::Result<Vec<i64>> {
    if markup_index::INDEXED_TAGS.contains(&tag)
        && let Ok(link) = value.parse::<i64>()
        && value == link.to_string()
    {
        let mut out = Vec::new();
        for id in markup_index::nodes(conn, tag, false, link)? {
            if source.holds(crate::nodes::is_hadith_node(conn, id)?) {
                out.push(id);
            }
        }
        return Ok(out);
    }
    let all = attribute_nodes_scan(conn, source)?;
    Ok(all
        .get(&(tag.to_owned(), value.to_owned()))
        .cloned()
        .unwrap_or_default())
}

/// Every `(tag, exact value of ربط)` of the texts of `source` with the nodes that carry it, ascending: one pass over
/// the table, for many searches at once.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails; a text that is not well-formed markup is reported as a conversion failure.
pub fn attribute_nodes_scan(
    conn: &Connection,
    source: Source,
) -> rusqlite::Result<BTreeMap<(String, String), Vec<i64>>> {
    let mut stmt = conn.prepare(
        "SELECT n.id, t(n.content), h.node_id IS NOT NULL FROM node n LEFT JOIN hadith h ON h.node_id = n.id
         WHERE n.content IS NOT NULL ORDER BY n.id",
    )?;
    let mut rows = stmt.query([])?;
    let mut out: BTreeMap<(String, String), BTreeSet<i64>> = BTreeMap::new();
    while let Some(r) = rows.next()? {
        let (id, content, hadith): (i64, Option<String>, bool) = (r.get(0)?, r.get(1)?, r.get(2)?);
        let Some(content) = content else { continue };
        if !source.holds(hadith) || !content.contains('<') {
            continue;
        }
        let content = crate::not_names::clear(id, content);
        let elements = crate::markup::parse(&content).map_err(|e| {
            rusqlite::Error::FromSqlConversionFailure(
                1,
                rusqlite::types::Type::Text,
                Box::new(std::io::Error::other(format!("node {id}: {e}"))),
            )
        })?;
        for e in elements {
            if let Some(v) = e.attrs.get("ربط") {
                out.entry((e.tag.clone(), v.clone()))
                    .or_default()
                    .insert(id);
            }
        }
    }
    Ok(out
        .into_iter()
        .map(|(k, v)| (k, v.into_iter().collect()))
        .collect())
}

/// What a case passes to a view: its first parameter, the comparison table of the dynamic views, and how many rows
/// are wanted (the big views are only counted past it).
#[derive(Debug, Clone, Copy, Default)]
pub struct Args {
    pub p1: Option<i64>,
    pub table: Option<i64>,
    pub limit: Option<usize>,
}

/// The rows of a view, at most `limit` of them, and how many rows the view has.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Out {
    pub rows: Vec<Row>,
    pub total: usize,
}

/// The rows of the view `name`, or `None` when no function answers it.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
#[must_use]
pub fn view(conn: &Connection, name: &str, args: &Args) -> Option<rusqlite::Result<Out>> {
    let found = lists::view(conn, name, args)
        .map(|r| {
            r.map(|rows| Out {
                total: rows.len(),
                rows,
            })
        })
        .or_else(|| nodes::view(conn, name, args))
        .or_else(|| people::view(conn, name, args))
        .or_else(|| critics::view(conn, name, args))
        .or_else(|| compare::view(conn, name, args))?;
    // the limit is applied here for every view (some stop reading early; `total` counts all the rows either way)
    Some(found.map(|mut o| {
        if let Some(l) = args.limit {
            o.rows.truncate(l);
        }
        o
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The two index tables' columns and a hadith row for node 6 only; no node texts, so an answer can only come from
    /// `markup_link`.
    fn indexed() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE markup_link (tag TEXT, in_list INTEGER, link INTEGER, nodes BLOB, PRIMARY KEY (tag, in_list, link)) WITHOUT ROWID;
             CREATE TABLE hadith (node_id INTEGER PRIMARY KEY);
             INSERT INTO hadith VALUES (6);",
        )
        .unwrap();
        conn.execute(
            "INSERT INTO markup_link VALUES ('علم_رجل', 0, 7098, ?1)",
            [crate::packed::pack_ids(&[6, 9]).unwrap()],
        )
        .unwrap();
        conn
    }

    #[test]
    fn a_name_of_the_indexes_is_found_from_the_markup_index_by_its_source() {
        let conn = indexed();
        assert_eq!(
            attribute_nodes(&conn, Source::Hadith, "علم_رجل", "7098").unwrap(),
            [6]
        );
        assert_eq!(
            attribute_nodes(&conn, Source::Services, "علم_رجل", "7098").unwrap(),
            [9]
        );
        assert!(
            attribute_nodes(&conn, Source::Hadith, "علم_رجل", "1")
                .unwrap()
                .is_empty()
        );
    }
}
