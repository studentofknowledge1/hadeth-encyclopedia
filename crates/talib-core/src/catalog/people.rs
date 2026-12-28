//! The catalog views over the narrators: lists, teachers and students, name forms, relations.

use rusqlite::Connection;

use super::sql::{ids, run, wrapped};
use super::{Args, Out, Row, Value};
use crate::{books, narrators};

/// The 30 columns of a narrator (the books he appears in written in one text, ` 1  2 `).
pub(super) fn narrator_columns(n: &narrators::Narrator) -> Row {
    vec![
        Value::Int(n.id),
        Value::opt_text(n.name.clone()),
        Value::opt_text(n.short_name.clone()),
        Value::opt_text(n.fame_name.clone()),
        Value::opt_text(n.kunya.clone()),
        Value::opt_text(n.laqab.clone()),
        Value::opt_text(n.nasab.clone()),
        Value::opt_text(n.tabaqa.clone()),
        Value::opt_int(n.tabaqa_num),
        Value::opt_text(n.birth_year.clone()),
        Value::opt_text(n.death_year.clone()),
        Value::opt_int(n.death_year_num),
        Value::opt_text(n.birth_city.clone()),
        Value::opt_text(n.death_city.clone()),
        Value::opt_text(n.living_city.clone()),
        Value::opt_text(n.kinship.clone()),
        Value::opt_text(n.madhhab.clone()),
        Value::opt_text(n.journey_city.clone()),
        Value::opt_text(n.journey_date.clone()),
        Value::opt_text(n.rank_ibn_hajar.clone()),
        Value::opt_text(n.rank_dhahabi.clone()),
        Value::opt_int(n.hadiths_count),
        Value::opt_text(n.notes.clone()),
        Value::opt_bool(n.is_narrator),
        Value::opt_bool(n.is_scholar),
        Value::opt_bool(n.is_noun),
        Value::opt_bool(n.is_for_work),
        Value::opt_bool(n.is_ambiguous),
        Value::opt_bool(n.has_narrations),
        Value::text(wrapped(&n.book_ids)),
    ]
}

fn out(rows: Vec<Row>, limit: Option<usize>) -> Out {
    let total = rows.len();
    let mut rows = rows;
    if let Some(l) = limit {
        rows.truncate(l);
    }
    Out { rows, total }
}

/// Full rows of the narrators in `list` (a SQL list of ids), by id.
fn narrator_rows(
    conn: &Connection,
    id_list: &[i64],
    limit: Option<usize>,
) -> rusqlite::Result<Out> {
    let mut rows = Vec::new();
    for &id in id_list.iter().take(limit.unwrap_or(usize::MAX)) {
        if let Some(n) = narrators::narrator(conn, id)? {
            rows.push(narrator_columns(&n));
        }
    }
    Ok(Out {
        rows,
        total: id_list.len(),
    })
}

/// A (teacher or student) with the hadiths they share, ordered by narrator id: `(narrator, count)`.
fn links(conn: &Connection, sql: &str, p: i64) -> rusqlite::Result<Vec<(i64, Option<i64>)>> {
    conn.prepare(sql)?
        .query_map([p], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect()
}

/// The first columns of a teacher-or-student list: ID, Name, EsmShuhra, Kunia, DeathYear, Tabaqa, HadithsCount, AbbName.
fn short_rows(conn: &Connection, found: &[(i64, Option<i64>)]) -> rusqlite::Result<Vec<Row>> {
    let mut found = found.to_vec();
    found.sort_by_key(|(id, _)| *id);
    let mut rows = Vec::new();
    for (id, count) in found {
        if let Some(n) = narrators::narrator(conn, id)? {
            rows.push(vec![
                Value::Int(n.id),
                Value::opt_text(n.name),
                Value::opt_text(n.fame_name),
                Value::opt_text(n.kunya),
                Value::opt_text(n.death_year),
                Value::opt_text(n.tabaqa),
                Value::opt_int(count),
                Value::opt_text(n.short_name),
            ]);
        }
    }
    Ok(rows)
}

/// `NounsShyoukhTalamize` joined with the narrator on one side: `(RawyID, ShyoukhID, HadithsCount, <30 columns>)`.
fn teacher_student(
    conn: &Connection,
    by_teacher: bool,
    limit: Option<usize>,
) -> rusqlite::Result<Out> {
    let (key, order) = if by_teacher {
        ("teacher_id", "n.short_name, l.teacher_id, l.student_id")
    } else {
        ("student_id", "l.student_id, l.teacher_id")
    };
    let sql = format!(
        "SELECT l.student_id, l.teacher_id, l.hadiths_count, n.id FROM narrator_teacher l JOIN narrator n ON n.id = l.{key}
         ORDER BY {order}"
    );
    let found: Vec<(i64, i64, Option<i64>, i64)> = conn
        .prepare(&sql)?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
        .collect::<Result<_, _>>()?;
    let total = found.len();
    let mut rows = Vec::new();
    for (student, teacher, count, narrator) in found.into_iter().take(limit.unwrap_or(usize::MAX)) {
        if let Some(n) = narrators::narrator(conn, narrator)? {
            let mut row = vec![
                Value::Int(student),
                Value::Int(teacher),
                Value::opt_int(count),
            ];
            row.extend(narrator_columns(&n));
            rows.push(row);
        }
    }
    Ok(Out { rows, total })
}

/// The distinct values of one text column of the narrators, each with the id of its first narrator, by that id.
fn first_with(conn: &Connection, column: &str) -> rusqlite::Result<Vec<Row>> {
    let sql = format!("SELECT id, {column} FROM narrator WHERE {column} <> '' ORDER BY id");
    let mut seen = std::collections::HashSet::new();
    let mut rows = Vec::new();
    for r in conn
        .prepare(&sql)?
        .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?
    {
        let (id, text) = r?;
        if seen.insert(text.clone()) {
            rows.push(vec![Value::Int(id), Value::Text(text)]);
        }
    }
    Ok(rows)
}

pub(super) fn view(conn: &Connection, name: &str, args: &Args) -> Option<rusqlite::Result<Out>> {
    let limit = args.limit;
    Some(match name {
        "Rwah" => ids(
            conn,
            "SELECT id FROM narrator WHERE is_narrator = 1 ORDER BY id",
            &[],
        )
        .and_then(|v| narrator_rows(conn, &v, limit)),
        "TaragemRwa" => narrator_rows(conn, &[args.p1?], limit).map(|mut o| {
            o.total = o.rows.len();
            o
        }),
        "RwahAbsName" => conn
            .prepare("SELECT id, name FROM narrator ORDER BY id")
            .and_then(|mut s| {
                s.query_map([], |r| {
                    Ok(vec![Value::opt_int(r.get(0)?), Value::opt_text(r.get(1)?)])
                })?
                .collect::<Result<Vec<Row>, _>>()
            })
            .map(|r| out(r, limit)),
        "RwahAbsKunia" => first_with(conn, "kunya").map(|r| out(r, limit)),
        "RwahAbsNasab" => first_with(conn, "nasab").map(|r| out(r, limit)),
        "RwahAbsTitle" => first_with(conn, "laqab").map(|r| out(r, limit)),
        "RawiShyoukh" => ids(
            conn,
            "SELECT teacher_id FROM narrator_teacher WHERE student_id = ?1 ORDER BY teacher_id",
            &[&args.p1?],
        )
        .and_then(|mut v| {
            v.dedup();
            narrator_rows(conn, &v, limit)
        }),
        "RawiTalamiz" => ids(
            conn,
            "SELECT student_id FROM narrator_teacher WHERE teacher_id = ?1 ORDER BY student_id",
            &[&args.p1?],
        )
        .and_then(|mut v| {
            v.dedup();
            narrator_rows(conn, &v, limit)
        }),
        "RawiShyoukhSP" => links(
            conn,
            "SELECT teacher_id, hadiths_count FROM narrator_teacher WHERE student_id = ?1",
            args.p1?,
        )
        .and_then(|f| short_rows(conn, &f))
        .map(|r| out(r, limit)),
        "RawiTalamizSP" => links(
            conn,
            "SELECT student_id, hadiths_count FROM narrator_teacher WHERE teacher_id = ?1",
            args.p1?,
        )
        .and_then(|f| short_rows(conn, &f))
        .map(|r| out(r, limit)),
        "Shyoukh" => teacher_student(conn, true, limit),
        "Talameez" => teacher_student(conn, false, limit),
        "RawyForms" => forms(conn, args.p1?).map(|r| out(r, limit)),
        "RawiFawaaed" => relation_firsts(conn, args.p1?).map(|r| out(r, limit)),
        "RawiBiography" => biography(conn, args.p1?).map(|r| out(r, limit)),
        "NounsRelationsNodeID" => relations_with_types(conn, limit),
        "RwahExpressionNodeID" => relations_with_topics(conn, limit),
        "Nouns_NounsRelations" => relations_cross_narrators(conn, limit),
        _ => return None,
    })
}

/// `RawyForms`: one row per written form of a narrator's name (the first of its text), with the form's total frequency.
fn forms(conn: &Connection, narrator: i64) -> rusqlite::Result<Vec<Row>> {
    let found = narrators::name_forms(conn, narrator)?;
    let mut rows = Vec::new();
    let mut done = std::collections::HashSet::new();
    for (id, form, text, _) in &found {
        if !done.insert(*form) {
            continue;
        }
        let sum: i64 = found
            .iter()
            .filter(|f| f.1 == *form)
            .map(|f| f.3.unwrap_or(0))
            .sum();
        rows.push(vec![
            Value::Int(*form),
            Value::Int(*id),
            Value::Int(narrator),
            Value::opt_text(text.clone()),
            Value::Int(sum),
        ]);
    }
    Ok(rows)
}

/// A relation joined with its type: type, text, first, second, type row, row.
type RelationRow = (i64, Option<String>, i64, i64, i64, i64);

/// `RawiFawaaed`: for each relation type a narrator has as the first side, the first relation.
fn relation_firsts(conn: &Connection, narrator: i64) -> rusqlite::Result<Vec<Row>> {
    let found: Vec<RelationRow> = conn
        .prepare(
            "SELECT r.type_id, t.text, r.first_id, r.second_id, t.id, r.seq FROM narrator_relation r
             JOIN narrator_relation_type t ON t.node_id = r.type_id WHERE r.first_id = ?1
             ORDER BY r.type_id, t.id, r.seq",
        )?
        .query_map([narrator], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?))
        })?
        .collect::<Result<_, _>>()?;
    let mut firsts: Vec<(i64, i64, Row)> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for (ty, text, a, b, type_row, row) in found {
        if seen.insert(ty) {
            firsts.push((
                type_row,
                row,
                vec![
                    Value::Int(ty),
                    Value::opt_text(text),
                    Value::Int(a),
                    Value::Int(b),
                ],
            ));
        }
    }
    firsts.sort_by_key(|(t, r, _)| (*t, *r));
    Ok(firsts.into_iter().map(|(_, _, r)| r).collect())
}

/// `RawiBiography`: the biography texts of a narrator with the book, by the death year of the book's author.
fn biography(conn: &Connection, narrator: i64) -> rusqlite::Result<Vec<Row>> {
    let sources = ids(
        conn,
        "SELECT s.service_node_id FROM narrator_biography_source s JOIN node n ON n.id = s.service_node_id
         JOIN book b ON b.id = n.book_id WHERE s.narrator_id = ?1
         ORDER BY b.takhreej_author_death_year, b.id, n.id",
        &[&narrator],
    )?;
    let mut rows = Vec::new();
    for id in sources {
        let Some(n) = crate::nodes::node(conn, id)? else {
            continue;
        };
        let Some(b) = books::book(conn, n.book_id)? else {
            continue;
        };
        let mut row = vec![
            Value::Int(n.id),
            Value::opt_text(n.book_title.clone()),
            Value::opt_text(n.content.clone()),
            Value::Int(n.book_id),
        ];
        row.extend(super::nodes::book_row(&b));
        rows.push(row);
    }
    Ok(rows)
}

/// The six columns of `NounsRelations`.
fn relation_columns(r: &rusqlite::Row<'_>, at: usize) -> rusqlite::Result<Row> {
    Ok(vec![
        Value::opt_int(r.get(at)?),
        Value::opt_int(r.get(at + 1)?),
        Value::opt_int(r.get(at + 2)?),
        Value::opt_int(r.get(at + 3)?),
        Value::opt_bool(r.get(at + 4)?),
        Value::opt_text(r.get(at + 5)?),
    ])
}

const RELATION: &str = "r.first_id, r.second_id, r.say_id, r.type_id, r.is_teacher, r.reserve";

/// `NounsRelationsNodeID`: the relations with their type (a type is a leaf when no type has it as parent; its
/// nested-set numbers are 0).
fn relations_with_types(conn: &Connection, limit: Option<usize>) -> rusqlite::Result<Out> {
    let sql = format!(
        "SELECT t.id, t.text, COALESCE(t.parent_id, 0), NOT EXISTS (SELECT 1 FROM narrator_relation_type y WHERE y.parent_id = t.id),
                t.node_id, {RELATION} FROM narrator_relation r JOIN narrator_relation_type t ON t.node_id = r.type_id
         ORDER BY r.rowid, t.id"
    );
    run(conn, &sql, &[], limit, |r| {
        let mut row = vec![
            Value::opt_int(r.get(0)?),
            Value::opt_text(r.get(1)?),
            Value::opt_int(r.get(2)?),
            Value::Bool(r.get::<_, bool>(3)?),
            Value::Int(0),
            Value::Int(0),
            Value::opt_int(r.get(4)?),
        ];
        row.extend(relation_columns(r, 5)?);
        Ok(row)
    })
}

/// `RwahExpressionNodeID`: the relations with the expression topic of their type.
fn relations_with_topics(conn: &Connection, limit: Option<usize>) -> rusqlite::Result<Out> {
    let numbers = crate::nested::tree_numbers(conn, "expression_topic")?;
    let sql = format!(
        "SELECT x.id, t(x.text), COALESCE(x.parent_id, 0), NOT EXISTS (SELECT 1 FROM expression_topic y WHERE y.parent_id = x.id),
                x.node_id, x.is_matn, x.is_isnad, x.is_narrator, x.is_colored, {RELATION}
         FROM narrator_relation r JOIN expression_topic x ON x.node_id = r.type_id ORDER BY r.rowid, x.id"
    );
    run(conn, &sql, &[], limit, |r| {
        let id: i64 = r.get(0)?;
        let (l, rr) = numbers.get(&id).copied().unwrap_or((0, 0));
        let mut row = vec![
            Value::Int(id),
            Value::opt_text(r.get(1)?),
            Value::opt_int(r.get(2)?),
            Value::Int(i64::from(r.get::<_, bool>(3)?)),
            Value::Int(l),
            Value::Int(rr),
            Value::opt_int(r.get(4)?),
            Value::opt_int(r.get(5)?),
            Value::opt_int(r.get(6)?),
            Value::opt_int(r.get(7)?),
            Value::opt_int(r.get(8)?),
        ];
        row.extend(relation_columns(r, 9)?);
        Ok(row)
    })
}

/// `Nouns_NounsRelations`: every narrator with every relation (a cross join, 600 million rows; only counted past the limit).
fn relations_cross_narrators(conn: &Connection, limit: Option<usize>) -> rusqlite::Result<Out> {
    let relations: i64 =
        conn.query_row("SELECT count(*) FROM narrator_relation", [], |r| r.get(0))?;
    let narrators_count: i64 = conn.query_row("SELECT count(*) FROM narrator", [], |r| r.get(0))?;
    let total = usize::try_from(relations * narrators_count).unwrap_or(usize::MAX);
    let take = limit.unwrap_or(total).min(total);
    let mut rows = Vec::new();
    let relation_rows: Vec<Row> = conn
        .prepare(&format!(
            "SELECT {RELATION} FROM narrator_relation r ORDER BY r.rowid LIMIT {take}"
        ))?
        .query_map([], |r| relation_columns(r, 0))?
        .collect::<Result<_, _>>()?;
    let ids: Vec<i64> = conn
        .prepare("SELECT id FROM narrator ORDER BY id")?
        .query_map([], |r| r.get(0))?
        .collect::<Result<_, _>>()?;
    'outer: for id in ids {
        let Some(n) = narrators::narrator(conn, id)? else {
            continue;
        };
        let columns = narrator_columns(&n);
        // Nouns without its second column (Name is kept, AbbName follows): the view lists ID, Name, AbbName, ...
        for rel in &relation_rows {
            if rows.len() >= take {
                break 'outer;
            }
            let mut row = rel.clone();
            row.extend(columns.iter().cloned());
            rows.push(row);
        }
    }
    Ok(Out { rows, total })
}
