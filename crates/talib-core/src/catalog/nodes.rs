//! The catalog views over the text nodes: `BookTOC_Hadith` / `BookTOC_Services` rows, the lists of nodes a service
//! names, the page rows, the joins with the book.

use std::cell::RefCell;
use std::collections::HashMap;

use rusqlite::{Connection, ToSql};

use super::sql::{ids, wrapped};
use super::{Args, Out, Row, Value};
use crate::{books, nested, nodes, takhreej};

type Numbers = HashMap<i64, (i64, i64)>;

/// Reads nodes into view rows; the nested-set numbers of a book are made once.
struct Reader<'a> {
    conn: &'a Connection,
    numbers: RefCell<HashMap<i64, Numbers>>,
}

fn text(v: &Option<String>) -> Value {
    Value::opt_text(v.clone())
}

impl<'a> Reader<'a> {
    fn new(conn: &'a Connection) -> Self {
        Self {
            conn,
            numbers: RefCell::new(HashMap::new()),
        }
    }

    fn left_right(&self, n: &nodes::Node) -> rusqlite::Result<(Value, Value)> {
        let mut all = self.numbers.borrow_mut();
        if let std::collections::hash_map::Entry::Vacant(e) = all.entry(n.book_id) {
            e.insert(nested::book_numbers(self.conn, n.book_id)?);
        }
        Ok(all[&n.book_id]
            .get(&n.id)
            .map_or((Value::Null, Value::Null), |&(l, r)| {
                (Value::Int(l), Value::Int(r))
            }))
    }

    /// The columns of `BookTOC_Services` (18) or, with `hadith`, of `BookTOC_Hadith` (23).
    fn row(&self, n: &nodes::Node, hadith: bool) -> rusqlite::Result<Row> {
        let (left, right) = self.left_right(n)?;
        let mut row = vec![
            Value::Int(n.id),
            Value::Int(n.book_id),
            text(&n.book_title),
            Value::Int(n.ordinal_in_book),
            text(&n.content),
            Value::opt_int(n.parent_id),
            Value::opt_bool(n.is_leaf),
            Value::opt_bool(n.is_paragraph),
            Value::opt_int(n.paragraph_id),
            Value::opt_int(n.next_paragraph),
            Value::opt_int(n.prev_paragraph),
            left,
            right,
            text(&n.section_text),
            text(&n.chapter_text),
            Value::opt_int(n.part_num),
            Value::opt_int(n.page_num),
        ];
        if hadith {
            let h = n.hadith.as_ref();
            row.push(h.map_or(Value::Null, |h| {
                Value::text(if h.takhreej_books.is_empty() {
                    " ".to_owned()
                } else {
                    wrapped(&h.takhreej_books)
                })
            }));
            row.push(text(&n.tarf));
            row.push(h.map_or(Value::Null, |h| text(&h.numbering_original)));
            row.push(h.map_or(Value::Null, |h| text(&h.numbering_print1)));
            row.push(h.map_or(Value::Null, |h| text(&h.numbering_print2)));
            row.push(h.map_or(Value::Null, |h| Value::opt_int(h.compiler_id)));
        } else {
            row.push(text(&n.tarf));
        }
        Ok(row)
    }

    fn node(&self, id: i64) -> rusqlite::Result<Option<nodes::Node>> {
        nodes::node(self.conn, id)
    }
}

pub(super) fn book_row(b: &books::BookRecord) -> Row {
    vec![
        Value::Int(b.id),
        Value::opt_text(b.title.clone()),
        Value::opt_text(b.summary.clone()),
        Value::opt_int(b.author_id),
        Value::opt_int(b.compiler_id),
        Value::opt_int(b.strength),
        Value::opt_int(b.fame),
        Value::opt_int(b.sort_order),
        Value::opt_text(b.takhreej_book.clone()),
        Value::opt_text(b.takhreej_author.clone()),
        Value::opt_int(b.takhreej_author_death_year),
        Value::opt_int(b.default_hadith_id),
        Value::opt_text(b.card_info.clone()),
        Value::opt_text(b.print1_edition.clone()),
        Value::opt_text(b.print2_edition.clone()),
        Value::opt_text(b.part_page_edition.clone()),
    ]
}

/// The rows of a list of node ids, `limit` of them at most (the rest is only counted).
fn list(
    conn: &Connection,
    node_ids: &[i64],
    hadith: bool,
    limit: Option<usize>,
) -> rusqlite::Result<Out> {
    let reader = Reader::new(conn);
    let mut rows = Vec::new();
    for &id in node_ids.iter().take(limit.unwrap_or(usize::MAX)) {
        if let Some(n) = reader.node(id)? {
            rows.push(reader.row(&n, hadith)?);
        }
    }
    Ok(Out {
        rows,
        total: node_ids.len(),
    })
}

fn distinct_ascending(mut v: Vec<i64>) -> Vec<i64> {
    v.sort_unstable();
    v.dedup();
    v
}

/// The hadiths a service of `type_id` names (or, with `reserve`, the ones whose reserve column holds it).
fn hadiths_with_service(conn: &Connection, filter: &str, p: i64) -> rusqlite::Result<Vec<i64>> {
    Ok(distinct_ascending(ids(
        conn,
        &format!("SELECT hadith_id FROM hadith_service WHERE {filter}"),
        &[&p],
    )?))
}

/// The service-book texts a hadith has under a type.
fn services_of(conn: &Connection, hadith: i64, types: &[i64]) -> rusqlite::Result<Vec<i64>> {
    let marks = vec!["?"; types.len()].join(",");
    let sql = format!(
        "SELECT service_node_id FROM hadith_service WHERE hadith_id = ?1 AND type_id IN ({marks}) ORDER BY seq"
    );
    let mut p: Vec<&dyn ToSql> = vec![&hadith];
    p.extend(types.iter().map(|t| t as &dyn ToSql));
    ids(conn, &sql, &p)
}

/// `SELECT * FROM BookTOC_x` rows with the book's columns after them (the `_Full` views).
fn with_book(
    conn: &Connection,
    node_ids: &[i64],
    hadith: bool,
    limit: Option<usize>,
    drop_book_id: bool,
) -> rusqlite::Result<Out> {
    let reader = Reader::new(conn);
    let mut rows = Vec::new();
    for &id in node_ids.iter().take(limit.unwrap_or(usize::MAX)) {
        let Some(n) = reader.node(id)? else { continue };
        let mut row = reader.row(&n, hadith)?;
        if let Some(b) = books::book(conn, n.book_id)? {
            let mut b = book_row(&b);
            if drop_book_id {
                // BookTOC_Services_Full adds only the title of the book
                b.truncate(2);
                b.remove(0);
            }
            row.extend(b);
        }
        rows.push(row);
    }
    Ok(Out {
        rows,
        total: node_ids.len(),
    })
}

fn all_ids(
    conn: &Connection,
    hadith: bool,
    extra: &str,
    order: &str,
) -> rusqlite::Result<Vec<i64>> {
    let cond = if hadith { "EXISTS" } else { "NOT EXISTS" };
    ids(
        conn,
        &format!(
            "SELECT n.id FROM node n WHERE {cond} (SELECT 1 FROM hadith h WHERE h.node_id = n.id){extra} ORDER BY {order}"
        ),
        &[],
    )
}

/// The 23 columns of `BookTOC_Hadith` of a node.
pub(super) fn hadith_columns(conn: &Connection, n: &nodes::Node) -> rusqlite::Result<Row> {
    Reader::new(conn).row(n, true)
}

pub(super) fn view(conn: &Connection, name: &str, args: &Args) -> Option<rusqlite::Result<Out>> {
    let limit = args.limit;
    let hadith_list = |v: rusqlite::Result<Vec<i64>>| {
        v.and_then(|v| list(conn, &distinct_ascending(v), true, limit))
    };
    let service_list = |v: rusqlite::Result<Vec<i64>>| {
        v.and_then(|v| list(conn, &distinct_ascending(v), false, limit))
    };
    Some(match name {
        "AhkamAhadithBookTOC" => hadith_list(hadiths_with_service(conn, "type_id = ?1", 1)),
        "AsbabAhadithBookTOC" => hadith_list(hadiths_with_service(conn, "type_id = ?1", 7)),
        "AmthalAhadithBookTOC" => hadith_list(hadiths_with_service(conn, "reserve = ?1", args.p1?)),
        "TakhreegGroup" => hadith_list(takhreej::hadiths_in_group(conn, args.p1?)),
        "HadithTakhreegList" => hadith_list(takhreej_degree(conn, args.p1?)),
        "Shwahed" => hadith_list(takhreej::additions(conn, args.p1?)),
        "SharhHadith" => service_list(services_of(conn, args.p1?, &[6])),
        "SharhHadithTakhGroup" => service_list(group_commentaries(conn, args.p1?)),
        "BookTOCServices" => {
            all_ids(conn, false, " AND n.book_id < 800", "n.id").and_then(|v| list(conn, &v, false, limit))
        }
        "BookToc_Hadith_Full" => {
            all_ids(conn, true, "", "n.book_id, n.id").and_then(|v| with_book(conn, &v, true, limit, false))
        }
        "BookTOC_Services_Full" => {
            all_ids(conn, false, "", "n.book_id, n.id").and_then(|v| with_book(conn, &v, false, limit, true))
        }
        "SBTocOrederDate" => all_ids(
            conn,
            false,
            "",
            "(SELECT takhreej_author_death_year FROM book b WHERE b.id = n.book_id), n.book_id, n.id",
        )
        .and_then(|v| with_book(conn, &v, false, limit, false)),
        "AhkamAhadithService" => service_rows(conn, &[1], true, limit),
        "EdragAhadithService" => service_rows(conn, &[2], true, limit),
        "MedicineAhadithBookTOC" => service_rows(conn, &[3], true, limit),
        "AmthalAhadithService" => service_rows(conn, &[4], true, limit),
        "TwatorAhadithService" => service_rows(conn, &[5], true, limit),
        "AsbabAhadithService" => service_rows(conn, &[7], true, limit),
        "AslMokhalefService" => service_rows(conn, &[11, 12, 13, 14], true, limit),
        "BiographyAhadithService" => service_rows(conn, &[17], false, limit),
        "TakhreegRwahBooks" => service_books(conn, 9, limit),
        "TakhreegShrohBooks" => service_books(conn, 8, limit),
        "TakhreegTakhreegBooks" => service_books(conn, 10, limit),
        "BookTOC_Lexicons" => joined(conn, "SELECT lexicon_id, item_id, service_node_id, service_node_id FROM lexicon_description", &["t", "i", "i"], limit),
        "BookTOC_Lexicons_Gareb" => joined(conn, "SELECT lexicon_id, item_id, service_node_id, service_node_id FROM lexicon_description WHERE lexicon_id = '1'", &["t", "i", "i"], limit),
        "BookTOC_Lexicons_Alam" => joined(conn, "SELECT lexicon_id, item_id, service_node_id, service_node_id FROM lexicon_description WHERE lexicon_id = '2'", &["t", "i", "i"], limit),
        "BookTOC_Lexicons_Countries" => joined(conn, "SELECT lexicon_id, item_id, service_node_id, service_node_id FROM lexicon_description WHERE lexicon_id = '3'", &["t", "i", "i"], limit),
        "NounsTranslationBookTOC" => joined(conn, "SELECT narrator_id, service_node_id, service_node_id FROM narrator_biography_source", &["i", "i"], limit),
        "ReadingAhadithBookTOC" => joined(conn, "SELECT ayah_id, service_node_id, service_node_id FROM ayah_qiraat_service", &["i", "i"], limit),
        "TafseerAhadithBookTOC" => joined(conn, "SELECT ayah_id, service_node_id, surah_id, ayah_num, service_node_id FROM ayah_service", &["i", "i", "i", "i"], limit),
        "MukhtalfList" => joined_after(
            conn,
            &format!("SELECT topic_node_id, service_node_id, service_node_id FROM controversy_service WHERE topic_node_id = {}", args.p1?),
            &["i", "i"],
            limit,
        ),
        "LexiconCountryItemsDesc" => lexicon_descriptions(conn, "3"),
        "LexiconGharebItemsDesc" => lexicon_descriptions(conn, "1"),
        "TakhreegOtherBooks" => other_books(conn, args.p1?),
        "BookPages" => book_pages(conn, limit),
        "CM_MainAhadith" => compound_matns(conn, limit),
        "HadithExpHitsNodeID" => small(
            conn,
            "SELECT h.topic_node_id, h.hit_id, x.id FROM expression_hit h JOIN expression_topic x ON x.node_id = h.topic_node_id
             ORDER BY x.id, h.rowid",
            |r| Ok(vec![Value::opt_int(r.get(0)?), Value::opt_int(r.get(1)?), Value::opt_int(r.get(2)?)]),
        ),
        "SubjectHitView" => subject_hits(conn, limit),
        _ => return None,
    })
}

/// `LexiconDescrp` of one lexicon: `(LexiconID, LexiconItemID, DescrpMainID)`.
fn lexicon_descriptions(conn: &Connection, lexicon: &str) -> rusqlite::Result<Out> {
    small(
        conn,
        &format!(
            "SELECT lexicon_id, item_id, service_node_id FROM lexicon_description WHERE lexicon_id = '{lexicon}'
             ORDER BY service_node_id, item_id"
        ),
        |r| Ok(vec![Value::opt_text(r.get(0)?), Value::opt_int(r.get(1)?), Value::opt_int(r.get(2)?)]),
    )
}

/// node, book, title, part, page, type, death year of the takhreej author, service row.
type OtherBook = (
    i64,
    i64,
    Option<String>,
    Option<i64>,
    Option<i64>,
    i64,
    Option<i64>,
    i64,
);

/// `TakhreegOtherBooks`: the other books (takhreej 9, sharh 8) that a hadith has, one row per text in the order of the
/// hadith's services, by type, then by the death year of the takhreej author.
fn other_books(conn: &Connection, hadith: i64) -> rusqlite::Result<Out> {
    let found: Vec<OtherBook> = conn
        .prepare(
            "SELECT n.id, n.book_id, b.title, n.part_num, n.page_num, s.type_id, b.takhreej_author_death_year, s.seq
             FROM hadith_service s JOIN node n ON n.id = s.service_node_id JOIN book b ON b.id = n.book_id
             WHERE s.hadith_id = ?1 AND s.type_id IN (8, 9) ORDER BY n.id, s.seq",
        )?
        .query_map([hadith], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?, r.get(7)?))
        })?
        .collect::<Result<_, _>>()?;
    let mut seen = std::collections::HashSet::new();
    let mut firsts: Vec<_> = found.into_iter().filter(|f| seen.insert(f.0)).collect();
    firsts.sort_by_key(|f| (f.5, f.6, f.7, f.0, f.1));
    let rows: Vec<Row> = firsts
        .into_iter()
        .map(|f| {
            vec![
                Value::Int(f.0),
                Value::Int(f.1),
                Value::opt_text(f.2),
                Value::opt_int(f.3),
                Value::opt_int(f.4),
                Value::Int(f.5),
            ]
        })
        .collect();
    Ok(Out {
        total: rows.len(),
        rows,
    })
}

/// A query small enough to read whole.
fn small(
    conn: &Connection,
    sql: &str,
    f: impl Fn(&rusqlite::Row<'_>) -> rusqlite::Result<Row>,
) -> rusqlite::Result<Out> {
    let rows: Vec<Row> = conn
        .prepare(sql)?
        .query_map([], f)?
        .collect::<Result<_, _>>()?;
    Ok(Out {
        total: rows.len(),
        rows,
    })
}

/// `HadithsServices` rows of the given types: `(hadith, service, type, reserve)`, or without the type column.
fn service_rows(
    conn: &Connection,
    types: &[i64],
    with_type: bool,
    limit: Option<usize>,
) -> rusqlite::Result<Out> {
    let list = types
        .iter()
        .map(i64::to_string)
        .collect::<Vec<_>>()
        .join(",");
    let total: usize = conn.query_row(
        &format!("SELECT count(*) FROM hadith_service WHERE type_id IN ({list})"),
        [],
        |r| r.get::<_, i64>(0).map(|n| usize::try_from(n).unwrap_or(0)),
    )?;
    let take = limit.map_or(-1, |l| i64::try_from(l).unwrap_or(i64::MAX));
    let rows = conn
        .prepare(&format!(
            "SELECT hadith_id, service_node_id, type_id, reserve FROM hadith_service WHERE type_id IN ({list})
             ORDER BY hadith_id, seq LIMIT {take}"
        ))?
        .query_map([], |r| {
            let mut row = vec![Value::opt_int(r.get(0)?), Value::opt_int(r.get(1)?)];
            if with_type {
                row.push(Value::opt_int(r.get(2)?));
            }
            row.push(Value::opt_int(r.get(3)?));
            Ok(row)
        })?
        .collect::<Result<_, _>>()?;
    Ok(Out { rows, total })
}

/// `Takhreeg…Books`: the service texts of a type as `(MainID, BookID, BookName)`, by book then text.
fn service_books(conn: &Connection, type_id: i64, limit: Option<usize>) -> rusqlite::Result<Out> {
    let mut o = small(
        conn,
        &format!(
            "SELECT n.id, n.book_id, b.title FROM hadith_service s JOIN node n ON n.id = s.service_node_id
             JOIN book b ON b.id = n.book_id WHERE s.type_id = {type_id} ORDER BY n.book_id, n.id, s.hadith_id, s.seq"
        ),
        |r| Ok(vec![Value::opt_int(r.get(0)?), Value::opt_int(r.get(1)?), Value::opt_text(r.get(2)?)]),
    )?;
    if let Some(l) = limit {
        o.rows.truncate(l);
    }
    Ok(o)
}

/// Rows whose first columns come from the query and whose service text (the node id in the column after the
/// `lead` ones) is expanded into the 18 columns of `BookTOC_Services`. The query's last column is that node id; it
/// is replaced by the text's columns.
fn joined(
    conn: &Connection,
    sql: &str,
    lead: &[&str],
    limit: Option<usize>,
) -> rusqlite::Result<Out> {
    joined_at(conn, sql, lead, limit, false)
}

/// As [`joined`], with the query's own columns after the text's.
fn joined_after(
    conn: &Connection,
    sql: &str,
    lead: &[&str],
    limit: Option<usize>,
) -> rusqlite::Result<Out> {
    joined_at(conn, sql, lead, limit, true)
}

fn joined_at(
    conn: &Connection,
    sql: &str,
    lead: &[&str],
    limit: Option<usize>,
    after: bool,
) -> rusqlite::Result<Out> {
    let reader = Reader::new(conn);
    let mut stmt = conn.prepare(sql)?;
    let n_cols = stmt.column_count();
    let mut found: Vec<(Row, i64)> = Vec::new();
    let mut it = stmt.query([])?;
    while let Some(r) = it.next()? {
        let mut head = Vec::new();
        for (i, kind) in lead.iter().enumerate() {
            head.push(match *kind {
                "t" => Value::opt_text(r.get::<_, Option<String>>(i)?),
                _ => Value::opt_int(r.get::<_, Option<i64>>(i)?),
            });
        }
        // the columns between the leads and the last one are plain integers (after-keys of the description)
        for i in lead.len()..n_cols - 1 {
            head.push(Value::opt_int(r.get::<_, Option<i64>>(i)?));
        }
        found.push((head, r.get(n_cols - 1)?));
    }
    // the join keeps the services that exist, ordered by the text
    let mut kept: Vec<(i64, Row)> = Vec::new();
    for (head, id) in found {
        let is_service: bool = conn
            .prepare_cached(
                "SELECT EXISTS(SELECT 1 FROM node n WHERE n.id = ?1 AND NOT EXISTS (SELECT 1 FROM hadith h WHERE h.node_id = n.id))",
            )?
            .query_row([id], |r| r.get(0))?;
        if is_service {
            kept.push((id, head));
        }
    }
    kept.sort_by_key(|(id, _)| *id);
    let total = kept.len();
    let mut rows = Vec::new();
    for (id, head) in kept.into_iter().take(limit.unwrap_or(usize::MAX)) {
        if let Some(n) = reader.node(id)? {
            let mut row = reader.row(&n, false)?;
            if after {
                row.extend(head);
            } else {
                row.splice(0..0, head);
            }
            rows.push(row);
        }
    }
    Ok(Out { rows, total })
}

/// `BookPages`: the hadith nodes with their pages.
fn book_pages(conn: &Connection, limit: Option<usize>) -> rusqlite::Result<Out> {
    let reader = Reader::new(conn);
    let pages: Vec<(i64, Vec<Value>)> = conn
        .prepare(
            "SELECT p.node_id, p.next_page_seq, p.prev_page_seq, p.page_seq, p.page_num, p.part_num FROM node_page p
             WHERE EXISTS (SELECT 1 FROM hadith h WHERE h.node_id = p.node_id) ORDER BY p.node_id, p.page_seq, p.rowid",
        )?
        .query_map([], |r| {
            Ok((
                r.get(0)?,
                (1..6).map(|i| Value::opt_int(r.get(i).unwrap_or(None))).collect(),
            ))
        })?
        .collect::<Result<_, _>>()?;
    let total = pages.len();
    let mut rows = Vec::new();
    for (id, tail) in pages.into_iter().take(limit.unwrap_or(usize::MAX)) {
        let Some(n) = reader.node(id)? else { continue };
        let full = reader.row(&n, true)?;
        // MainID, BookID, ID, Content .. ChapterText: columns 0, 1, 3 and 4..=14 of the hadith row
        let mut row = vec![full[0].clone(), full[1].clone(), full[3].clone()];
        row.extend(full[4..=14].iter().cloned());
        row.extend(tail);
        rows.push(row);
    }
    Ok(Out { rows, total })
}

/// `CM_MainAhadith`: the compound matns with the hadith they belong to.
fn compound_matns(conn: &Connection, limit: Option<usize>) -> rusqlite::Result<Out> {
    let reader = Reader::new(conn);
    let found: Vec<(i64, Option<String>, i64, Option<String>)> = conn
        .prepare(
            "SELECT c.id, t(c.matn), c.hadith_id, t(c.isnad_summary) FROM compound_matn c
             WHERE EXISTS (SELECT 1 FROM hadith h WHERE h.node_id = c.hadith_id) ORDER BY c.id",
        )?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
        .collect::<Result<_, _>>()?;
    let total = found.len();
    let mut rows = Vec::new();
    for (id, matn, hadith, summary) in found.into_iter().take(limit.unwrap_or(usize::MAX)) {
        let Some(n) = reader.node(hadith)? else {
            continue;
        };
        let mut row = vec![
            Value::Int(id),
            Value::opt_text(matn),
            Value::Int(hadith),
            Value::opt_text(summary),
        ];
        row.extend(reader.row(&n, true)?);
        rows.push(row);
    }
    Ok(Out { rows, total })
}

/// `SubjectHitView`: the hits of the subjects with the subject's numbers and title.
fn subject_hits(conn: &Connection, limit: Option<usize>) -> rusqlite::Result<Out> {
    let numbers = nested::tree_numbers(conn, "subject")?;
    let total: i64 = conn.query_row(
        "SELECT count(*) FROM subject_hit h JOIN subject s ON s.id = h.subject_id",
        [],
        |r| r.get(0),
    )?;
    let take = limit.map_or(-1, |l| i64::try_from(l).unwrap_or(i64::MAX));
    let rows = conn
        .prepare(&format!(
            "SELECT h.id, h.subject_id, h.node_id, s.node_id, s.title FROM subject_hit h JOIN subject s ON s.id = h.subject_id
             ORDER BY h.id LIMIT {take}"
        ))?
        .query_map([], |r| {
            let subject: i64 = r.get(1)?;
            let (l, rr) = numbers.get(&subject).copied().unwrap_or((0, 0));
            Ok(vec![
                Value::opt_int(r.get(0)?),
                Value::Int(subject),
                Value::opt_int(r.get(2)?),
                Value::opt_int(r.get(3)?),
                Value::Int(l),
                Value::Int(rr),
                Value::opt_text(r.get(4)?),
            ])
        })?
        .collect::<Result<_, _>>()?;
    Ok(Out {
        rows,
        total: usize::try_from(total).unwrap_or(0),
    })
}

/// `HadithTakhreegList`: the hadiths of the takhreej groups of a hadith that have the degree service (bit 6).
fn takhreej_degree(conn: &Connection, hadith: i64) -> rusqlite::Result<Vec<i64>> {
    let mut v = Vec::new();
    for h in takhreej::hadiths_sharing_a_group(conn, hadith)? {
        let degree: i64 = conn
            .prepare_cached("SELECT (COALESCE(services_mask, 0) >> 6) & 1 FROM node WHERE id = ?1")?
            .query_row([h], |r| r.get(0))?;
        if degree == 1 {
            v.push(h);
        }
    }
    Ok(v)
}

/// `SharhHadithTakhGroup`: the commentaries of the other hadiths of a hadith's takhreej groups.
fn group_commentaries(conn: &Connection, hadith: i64) -> rusqlite::Result<Vec<i64>> {
    let mut v = Vec::new();
    for m in takhreej::hadiths_sharing_a_group(conn, hadith)? {
        if m != hadith {
            v.extend(services_of(conn, m, &[6])?);
        }
    }
    Ok(v)
}
