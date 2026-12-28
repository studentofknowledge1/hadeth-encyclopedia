//! The catalog views over the small tables: books, categories, lexicons, trees of topics, the lists of the screens.

use rusqlite::{Connection, ToSql};

use super::sql::{int, text};
use super::{Args, Row, Value};
use crate::nested;

type Res = rusqlite::Result<Vec<Row>>;

fn run(
    conn: &Connection,
    sql: &str,
    params: &[&dyn ToSql],
    f: impl Fn(&rusqlite::Row<'_>) -> rusqlite::Result<Row>,
) -> Res {
    conn.prepare(sql)?.query_map(params, f)?.collect()
}

/// A leaf flag given as a number (0 or 1).
fn leaf(r: &rusqlite::Row<'_>, i: usize) -> rusqlite::Result<Value> {
    Ok(Value::Int(i64::from(r.get::<_, bool>(i)?)))
}

fn flag(r: &rusqlite::Row<'_>, i: usize) -> rusqlite::Result<Value> {
    Ok(Value::opt_bool(r.get(i)?))
}

pub(super) fn view(conn: &Connection, name: &str, args: &Args) -> Option<Res> {
    Some(match name {
        "AhadithBooks" => run(
            conn,
            "SELECT id, title, author_id FROM book WHERE id < 34 ORDER BY id",
            &[],
            |r| Ok(vec![int(r, 0)?, text(r, 1)?, int(r, 2)?]),
        ),
        "AmthalList" => crate::lists::proverbs(conn).map(|v| {
            v.into_iter()
                .map(|(id, text)| vec![Value::Int(id), Value::opt_text(text)])
                .collect()
        }),
        "AtharMawkof" => group_items(conn, 1),
        "AtharMaktoa" => group_items(conn, 2),
        "Athaar" => group_items(conn, args.p1?),
        "TafseerSura" => run(
            conn,
            "SELECT id, name, has_tafsir, has_qiraat FROM surah WHERE has_tafsir = 1 ORDER BY id",
            &[],
            |r| Ok(vec![int(r, 0)?, text(r, 1)?, flag(r, 2)?, flag(r, 3)?]),
        ),
        "TafseerAya" => run(
            conn,
            "SELECT id, surah_id, ayah_num, text, has_tafsir, has_qiraat, qiraat_text FROM ayah
             WHERE has_tafsir = 1 AND surah_id = ?1 ORDER BY id",
            &[&args.p1?],
            |r| {
                Ok(vec![int(r, 0)?, int(r, 1)?, int(r, 2)?, text(r, 3)?, flag(r, 4)?, flag(r, 5)?, text(r, 6)?])
            },
        ),
        "IndexItemOrdered" => run(
            conn,
            "SELECT id, title, index_id FROM index_item ORDER BY title, id",
            &[],
            |r| Ok(vec![int(r, 0)?, text(r, 1)?, int(r, 2)?]),
        ),
        "NounsGarhOrder" => run(
            conn,
            "SELECT id, text, sort, is_taqrib FROM jarh_term ORDER BY text, id",
            &[],
            |r| Ok(vec![int(r, 0)?, text(r, 1)?, int(r, 2)?, flag(r, 3)?]),
        ),
        "HighestRwah" => chain_roots(conn),
        "AsaneedExpressionTree" => expression_topics(conn, "is_isnad"),
        "MutonExpressionTree" => expression_topics(conn, "is_matn"),
        "RwahExpressionTree" => expression_topics(conn, "is_narrator"),
        "MutonHierarchy" => hierarchy(conn, false),
        "MutonHierarchyBooks" => hierarchy(conn, true),
        "subjectSec" => subject_sections(conn),
        "AsanedDispRelationTypes" => run(
            conn,
            "SELECT id, name FROM isnad_relation_type WHERE id IN (SELECT relation_type_id FROM isnad_relation) ORDER BY id",
            &[],
            |r| Ok(vec![int(r, 0)?, text(r, 1)?]),
        ),
        "ScientestsExpressions" => run(
            conn,
            "SELECT id, short_name FROM narrator
             WHERE id IN (SELECT scholar_id FROM expression_saying) ORDER BY id",
            &[],
            |r| Ok(vec![int(r, 0)?, text(r, 1)?]),
        ),
        "HadithBooks" => hadith_books(conn),
        "ServiceBooks" => service_books(conn, 49),
        "Servicesbooks_" => service_books(conn, 45),
        "HadithBooksExtraRwah" => run(
            conn,
            "SELECT e.book_id, b.title, e.narrator_id, n.short_name, e.hadiths_count
             FROM book_extra_narrator e JOIN book b ON b.id = e.book_id JOIN narrator n ON n.id = e.narrator_id
             ORDER BY e.book_id, e.narrator_id",
            &[],
            |r| Ok(vec![int(r, 0)?, text(r, 1)?, int(r, 2)?, text(r, 3)?, int(r, 4)?]),
        ),
        "RwahBooks" => narrator_books_first(conn),
        "BookPrint1Edition" => edition(conn, args.p1?, "print1_edition"),
        "BookPrint2Edition" => edition(conn, args.p1?, "print2_edition"),
        "AalamLexicon" | "LexiconAalamItems" => lexicon_items(conn, Some(2), "id"),
        "GhareebLexicon" => lexicon_items(conn, Some(1), "id"),
        "CountryLexicon" => lexicon_items(conn, Some(3), "id"),
        "LexiconItemsOID" => lexicon_items(conn, None, "id"),
        "LexiconItemsO" => lexicon_items(conn, None, "text"),
        _ => return None,
    })
}

fn group_items(conn: &Connection, list: i64) -> Res {
    run(
        conn,
        "SELECT list_id, id, text FROM group_list_item WHERE list_id = ?1 ORDER BY id",
        &[&list],
        |r| Ok(vec![int(r, 0)?, int(r, 1)?, text(r, 2)?]),
    )
}

/// `LexiconItems`: the lexicon's own columns, a leaf being an item no other item names as its parent.
fn lexicon_items(conn: &Connection, lexicon: Option<i64>, order: &str) -> Res {
    let sql = format!(
        "SELECT x.lexicon_id, x.id, x.text, x.parent_id, x.left_value, x.right_value,
                NOT EXISTS (SELECT 1 FROM lexicon_item y WHERE y.lexicon_id = x.lexicon_id AND y.parent_id = x.id),
                x.link_id, x.results_count
         FROM lexicon_item x WHERE (?1 IS NULL OR x.lexicon_id = ?1) ORDER BY x.{order}, x.lexicon_id, x.id"
    );
    run(conn, &sql, &[&lexicon], |r| {
        Ok(vec![
            int(r, 0)?,
            int(r, 1)?,
            text(r, 2)?,
            int(r, 3)?,
            int(r, 4)?,
            int(r, 5)?,
            leaf(r, 6)?,
            int(r, 7)?,
            int(r, 8)?,
        ])
    })
}

fn chain_roots(conn: &Connection) -> Res {
    let numbers = nested::tree_numbers(conn, "chain_tree")?;
    run(
        conn,
        "SELECT x.id, x.name, COALESCE(x.parent_id, 0), NOT EXISTS (SELECT 1 FROM chain_tree y WHERE y.parent_id = x.id),
                x.narrator_id, x.is_marfu, x.is_mawquf, x.is_maqtu, x.is_marfu_hukm
         FROM chain_tree x WHERE COALESCE(x.parent_id, 0) = 0 ORDER BY x.id",
        &[],
        |r| {
            let id: i64 = r.get(0)?;
            let (l, rr) = numbers.get(&id).copied().unwrap_or((0, 0));
            Ok(vec![
                Value::Int(id),
                text(r, 1)?,
                int(r, 2)?,
                flag(r, 3)?,
                Value::Int(l),
                Value::Int(rr),
                int(r, 4)?,
                flag(r, 5)?,
                flag(r, 6)?,
                flag(r, 7)?,
                flag(r, 8)?,
            ])
        },
    )
}

/// The topics of the expression tree that are about the matn, the isnad or the narrators (`column`).
fn expression_topics(conn: &Connection, column: &str) -> Res {
    let numbers = nested::tree_numbers(conn, "expression_topic")?;
    let sql = format!(
        "SELECT x.id, t(x.text), COALESCE(x.parent_id, 0), NOT EXISTS (SELECT 1 FROM expression_topic y WHERE y.parent_id = x.id),
                x.node_id, x.is_matn, x.is_isnad, x.is_narrator, x.is_colored
         FROM expression_topic x WHERE x.{column} = 1 ORDER BY x.id"
    );
    run(conn, &sql, &[], |r| {
        let id: i64 = r.get(0)?;
        let (l, rr) = numbers.get(&id).copied().unwrap_or((0, 0));
        Ok(vec![
            Value::Int(id),
            text(r, 1)?,
            int(r, 2)?,
            leaf(r, 3)?,
            Value::Int(l),
            Value::Int(rr),
            int(r, 4)?,
            int(r, 5)?,
            int(r, 6)?,
            int(r, 7)?,
            int(r, 8)?,
        ])
    })
}

/// The categories of the services below the hadith books (`Sections` with 2 < left and right < 69).
fn hierarchy(conn: &Connection, leaves_only: bool) -> Res {
    let numbers = nested::tree_numbers(conn, "category")?;
    let mut rows = Vec::new();
    let mut stmt = conn.prepare(
        "SELECT x.id, x.name, COALESCE(x.parent_id, 0), NOT EXISTS (SELECT 1 FROM category y WHERE y.parent_id = x.id)
         FROM category x ORDER BY x.id",
    )?;
    let mut it = stmt.query([])?;
    while let Some(r) = it.next()? {
        let id: i64 = r.get(0)?;
        let (l, rr) = numbers.get(&id).copied().unwrap_or((0, 0));
        let leaf: bool = r.get(3)?;
        if l > 2 && rr < 69 && (!leaves_only || leaf) {
            rows.push(vec![
                Value::Int(id),
                text(r, 1)?,
                int(r, 2)?,
                Value::Bool(leaf),
                Value::Int(l),
                Value::Int(rr),
            ]);
        }
    }
    Ok(rows)
}

fn subject_sections(conn: &Connection) -> Res {
    let numbers = nested::tree_numbers(conn, "subject")?;
    run(
        conn,
        "SELECT id, title FROM subject WHERE parent_id = 1 ORDER BY id",
        &[],
        |r| {
            let id: i64 = r.get(0)?;
            let (l, rr) = numbers.get(&id).copied().unwrap_or((0, 0));
            Ok(vec![
                Value::Int(id),
                text(r, 1)?,
                Value::Int(l),
                Value::Int(rr),
            ])
        },
    )
}

fn books_within(
    conn: &Connection,
    left: i64,
    right: i64,
) -> rusqlite::Result<Vec<crate::books::BookListing>> {
    let ids = crate::books::categories_within(conn, left, right)?;
    crate::books::books_in_categories(conn, &ids)
}

fn hadith_books(conn: &Connection) -> Res {
    Ok(books_within(conn, 2, 23)?
        .into_iter()
        .map(|b| {
            vec![
                Value::Int(b.book_id),
                Value::Int(b.category_id),
                Value::text(b.title),
                Value::opt_text(b.author_short_name),
                Value::opt_int(b.author_death_year),
                Value::text(b.category_name),
                Value::opt_int(b.default_hadith_id),
                Value::opt_text(b.print1_edition),
                Value::opt_text(b.print2_edition),
                Value::opt_text(b.part_page_edition),
            ]
        })
        .collect())
}

fn service_books(conn: &Connection, right: i64) -> Res {
    Ok(books_within(conn, 24, right)?
        .into_iter()
        .map(|b| {
            vec![
                Value::Int(b.category_parent_id),
                Value::Int(b.book_id),
                Value::Int(b.category_id),
                Value::text(b.title),
                Value::opt_text(b.author_short_name),
                Value::opt_int(b.author_death_year),
                Value::text(b.category_name),
            ]
        })
        .collect())
}

/// The first book (in id order) that has a narrator, with the number of such books.
fn narrator_books_first(conn: &Connection) -> Res {
    let ids: Vec<i64> = conn
        .prepare("SELECT id FROM book WHERE id IN (SELECT book_id FROM narrator_book) ORDER BY id")?
        .query_map([], |r| r.get(0))?
        .collect::<Result<_, _>>()?;
    let Some(&first) = ids.first() else {
        return Ok(Vec::new());
    };
    let Some(b) = crate::books::book(conn, first)? else {
        return Ok(Vec::new());
    };
    Ok(vec![vec![
        Value::Int(b.id),
        Value::opt_text(b.title),
        Value::opt_text(b.summary),
        Value::opt_int(b.author_id),
        Value::opt_int(b.compiler_id),
        Value::opt_int(b.strength),
        Value::opt_int(b.fame),
        Value::opt_int(b.sort_order),
        Value::opt_text(b.takhreej_book),
        Value::opt_text(b.takhreej_author),
        Value::opt_int(b.takhreej_author_death_year),
        Value::opt_int(b.default_hadith_id),
        Value::opt_text(b.card_info),
        Value::opt_text(b.print1_edition),
        Value::opt_text(b.print2_edition),
        Value::opt_text(b.part_page_edition),
        Value::Int(i64::try_from(ids.len()).unwrap_or(i64::MAX)),
    ]])
}

/// One edition column of the book that holds the node.
fn edition(conn: &Connection, node: i64, column: &str) -> Res {
    let sql = format!(
        "SELECT {column} FROM book WHERE id IN (SELECT book_id FROM node WHERE id = ?1) ORDER BY id"
    );
    run(conn, &sql, &[&node], |r| Ok(vec![text(r, 0)?]))
}
