//! The catalog views over the sayings of scholars on narrators, the judgments on hadiths, and the chains.

use rusqlite::Connection;

use super::sql::{int, run, text, wrapped};
use super::{Args, Out, Row, Value};
use crate::{narrators, nodes};

/// The pairs `(say, critic)`, the rows of the views of sayings.
const SAY_PAIRS: &str = "critic_say s JOIN critic_say_critic sc ON sc.say_id = s.id JOIN critic c ON c.id = sc.critic_id";

fn say_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<Row> {
    // s.id, s.narrator_id, sc.critic_id, t(s.text), s.sort
    Ok(vec![
        int(r, 0)?,
        int(r, 1)?,
        int(r, 2)?,
        text(r, 3)?,
        int(r, 4)?,
    ])
}

pub(super) fn view(conn: &Connection, name: &str, args: &Args) -> Option<rusqlite::Result<Out>> {
    let limit = args.limit;
    Some(match name {
        "ScientistRWAHSay" => run(
            conn,
            &format!(
                "SELECT s.id, c.scholar_name, c.relater_name, t(s.text), s.narrator_id FROM {SAY_PAIRS} ORDER BY c.id, sc.seq"
            ),
            &[],
            limit,
            |r| Ok(vec![int(r, 0)?, text(r, 1)?, text(r, 2)?, text(r, 3)?, int(r, 4)?]),
        ),
        "ScientistRawySay" => run(
            conn,
            &format!(
                "SELECT s.id, c.scholar_name, c.relater_name, n.short_name, t(s.text), s.narrator_id FROM {SAY_PAIRS}
                 JOIN narrator n ON n.id = s.narrator_id ORDER BY n.id, c.id, sc.seq"
            ),
            &[],
            limit,
            |r| Ok(vec![int(r, 0)?, text(r, 1)?, text(r, 2)?, text(r, 3)?, text(r, 4)?, int(r, 5)?]),
        ),
        "ScientistRwahSays" => run(
            conn,
            &format!(
                "SELECT s.id, s.narrator_id, sc.critic_id, t(s.text), s.sort, c.id, c.scholar_id, c.relater_id, c.scholar_name,
                        c.relater_name FROM {SAY_PAIRS} ORDER BY c.id, sc.seq"
            ),
            &[],
            limit,
            |r| {
                let mut row = say_row(r)?;
                row.extend([int(r, 5)?, int(r, 6)?, int(r, 7)?, text(r, 8)?, text(r, 9)?]);
                Ok(row)
            },
        ),
        "ScientistRwahSaysOrdered" => scholar_says_ordered(conn, limit),
        "JudgeScientestsRwah" => says_with_narrator(
            conn,
            "SELECT s.id, s.narrator_id, sc.critic_id, t(s.text), s.sort, n.id FROM critic_say s
             JOIN critic_say_critic sc ON sc.say_id = s.id JOIN narrator n ON n.id = s.narrator_id
             ORDER BY n.id, sc.seq",
            5,
            limit,
        ),
        "HadithScientestsJudge" => run(
            conn,
            "SELECT p.id, p.name FROM judgment_scholar p WHERE p.id IN (SELECT j.scholar_id FROM judgment j WHERE j.id IN
             (SELECT judgment_id FROM judgment_hadith WHERE hadith_id = ?1)) ORDER BY p.id",
            &[&args.p1?],
            limit,
            |r| Ok(vec![int(r, 0)?, text(r, 1)?]),
        ),
        "HadithScJudgeSays" => run(
            conn,
            "SELECT id, scholar_id, t(text), link_id FROM judgment WHERE scholar_id = ?1 ORDER BY id",
            &[&args.p1?],
            limit,
            |r| Ok(vec![int(r, 0)?, int(r, 1)?, text(r, 2)?, int(r, 3)?]),
        ),
        "ScientistsCriticizeRawi" => criticize(conn, args.p1?),
        "ScientistsCriticizeRawiDeath" => criticize_death(conn, args.p1?),
        "ScSaysInHadithScience" => run(
            conn,
            "SELECT e.topic_node_id, t(x.text) FROM expression_saying e JOIN expression_topic x ON x.node_id = e.topic_node_id
             WHERE e.scholar_id = ?1 ORDER BY e.rowid",
            &[&args.p1?],
            None,
            |r| Ok(vec![int(r, 0)?, text(r, 1)?]),
        )
        .map(|mut o| {
            // DISTINCT ON (node, text): the first of each, in the order of the first sayings
            let mut seen = std::collections::HashSet::new();
            o.rows.retain(|r| seen.insert(r.clone().into_iter().map(|v| format!("{v:?}")).collect::<Vec<_>>()));
            o.total = o.rows.len();
            o
        }),
        "HadithAsanedInfo" => run(
            conn,
            "SELECT i.id, i.hadiths_count, h.hadith_id, h.isnad_id, h.isnad_kind, h.tahdith_chain_id,
                    COALESCE(n.book_id, m.book_id)
             FROM isnad i JOIN hadith_isnad h ON h.isnad_id = i.id
             LEFT JOIN node n ON n.id = h.hadith_id LEFT JOIN missing_hadith m ON m.hadith_id = h.hadith_id
             ORDER BY h.rowid",
            &[],
            limit,
            |r| {
                let id: i64 = r.get(0)?;
                Ok(vec![
                    Value::Int(id),
                    Value::text(list(conn, "isnad_narrator", "narrator_id", id)?),
                    Value::text(list(conn, "isnad_type_item", "type_id", id)?),
                    int(r, 1)?,
                    int(r, 2)?,
                    int(r, 6)?,
                    int(r, 3)?,
                    int(r, 4)?,
                    int(r, 5)?,
                ])
            },
        ),
        "JudgeScientestsHadith" => (|| {
            let found: Vec<TakhreejKey> = conn
                .prepare(
                    "SELECT hadith_id, group_id, compound_matn_id, pivot_name, pivot_id, chain_narrators, matn_length, is_story
                     FROM takhreej ORDER BY hadith_id, seq",
                )?
                .query_map([], |r| {
                    Ok(vec![
                        int(r, 0)?,
                        int(r, 1)?,
                        int(r, 2)?,
                        text(r, 3)?,
                        int(r, 4)?,
                        text(r, 5)?,
                        int(r, 6)?,
                        Value::opt_int(r.get(7)?),
                    ])
                })?
                .collect::<Result<_, _>>()?;
            let reader_total = found.len();
            let mut rows = Vec::new();
            for head in found.into_iter().take(limit.unwrap_or(usize::MAX)) {
                let Value::Int(h) = head[0] else { continue };
                let Some(n) = nodes::node(conn, h)? else { continue };
                let mut row = head;
                row.push(Value::Int(n.book_id));
                row.extend(super::nodes::hadith_columns(conn, &n)?);
                rows.push(row);
            }
            Ok(Out {
                rows,
                total: reader_total,
            })
        })(),
        _ => return None,
    })
}

type TakhreejKey = Row;

/// The wrapped list of a table's column for an isnad, in the order of its positions (` 4677  4494 `).
fn list(conn: &Connection, table: &str, column: &str, id: i64) -> rusqlite::Result<String> {
    let items: Vec<i64> = conn
        .prepare(&format!(
            "SELECT {column} FROM {table} WHERE isnad_id = ?1 ORDER BY pos"
        ))?
        .query_map([id], |r| r.get(0))?
        .collect::<Result<_, _>>()?;
    Ok(wrapped(&items))
}

fn scholar_says_ordered(conn: &Connection, limit: Option<usize>) -> rusqlite::Result<Out> {
    says_with_narrator(
        conn,
        &format!(
            "SELECT s.id, s.narrator_id, sc.critic_id, t(s.text), s.sort, c.id, c.scholar_id, c.relater_id, c.scholar_name,
                    c.relater_name, n.id FROM {SAY_PAIRS} JOIN narrator n ON n.id = c.scholar_id
             ORDER BY n.death_year_num, n.id, c.id, sc.seq"
        ),
        10,
        limit,
    )
}

/// Rows of `lead` columns followed by the 30 columns of the narrator named by the query's next column.
fn says_with_narrator(
    conn: &Connection,
    sql: &str,
    lead: usize,
    limit: Option<usize>,
) -> rusqlite::Result<Out> {
    let found: Vec<(Row, i64)> = conn
        .prepare(sql)?
        .query_map([], |r| {
            let mut row = Vec::new();
            for i in 0..lead {
                row.push(match r.get::<_, rusqlite::types::Value>(i)? {
                    rusqlite::types::Value::Integer(n) => Value::Int(n),
                    rusqlite::types::Value::Text(t) => Value::Text(t),
                    _ => Value::Null,
                });
            }
            Ok((row, r.get(lead)?))
        })?
        .collect::<Result<_, _>>()?;
    let total = found.len();
    let mut rows = Vec::new();
    for (mut row, who) in found.into_iter().take(limit.unwrap_or(usize::MAX)) {
        let Some(n) = narrators::narrator(conn, who)? else {
            continue;
        };
        row.extend(super::people::narrator_columns(&n));
        rows.push(row);
    }
    Ok(Out { rows, total })
}

/// The says of a narrator with their critics, in the order of the data's rows: `(say, pair order, critic)`.
fn narrator_pairs(conn: &Connection, narrator: i64) -> rusqlite::Result<Vec<Row>> {
    conn.prepare(&format!(
        "SELECT c.id, c.scholar_id, c.relater_id, c.scholar_name, c.relater_name, s.id, s.narrator_id, sc.critic_id,
                t(s.text), s.sort FROM {SAY_PAIRS} WHERE s.narrator_id = ?1 ORDER BY sc.seq, c.id"
    ))?
    .query_map([narrator], |r| {
        Ok(vec![
            int(r, 0)?,
            int(r, 1)?,
            int(r, 2)?,
            text(r, 3)?,
            text(r, 4)?,
            int(r, 5)?,
            int(r, 6)?,
            int(r, 7)?,
            text(r, 8)?,
            int(r, 9)?,
        ])
    })?
    .collect()
}

fn sort_of(row: &Row) -> Option<i64> {
    match row[9] {
        Value::Int(n) => Some(n),
        _ => None,
    }
}

/// `ScientistsCriticizeRawi`: for each scholar who spoke of the narrator, the first saying, with the smallest sort of
/// the scholar's sayings, by that smallest sort.
fn criticize(conn: &Connection, narrator: i64) -> rusqlite::Result<Out> {
    let pairs = narrator_pairs(conn, narrator)?;
    let mut firsts: Vec<(Option<i64>, usize, Row)> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for (i, row) in pairs.iter().enumerate() {
        let Value::Int(scholar) = row[1] else {
            continue;
        };
        if !seen.insert(scholar) {
            continue;
        }
        let min = pairs
            .iter()
            .filter(|p| p[1] == row[1])
            .filter_map(sort_of)
            .min();
        let mut out = vec![
            row[0].clone(),
            row[1].clone(),
            row[2].clone(),
            row[3].clone(),
            row[4].clone(),
            row[5].clone(),
            row[6].clone(),
            row[7].clone(),
            row[8].clone(),
            row[9].clone(),
        ];
        out.push(Value::opt_int(min));
        firsts.push((min, i, out));
    }
    firsts.sort_by_key(|(m, i, _)| (*m, *i));
    let rows: Vec<Row> = firsts.into_iter().map(|(_, _, r)| r).collect();
    Ok(Out {
        total: rows.len(),
        rows,
    })
}

/// `ScientistsCriticizeRawiDeath`: the scholars who spoke of the narrator: `(ID, AbbName, DeathYearNum, ScientistID, RawyID)`.
fn criticize_death(conn: &Connection, narrator: i64) -> rusqlite::Result<Out> {
    let pairs = narrator_pairs(conn, narrator)?;
    let mut found: Vec<(Option<i64>, usize, Row)> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for (i, row) in pairs.iter().enumerate() {
        let Value::Int(scholar) = row[1] else {
            continue;
        };
        if !seen.insert(scholar) {
            continue;
        }
        let Some(n) = narrators::narrator(conn, scholar)? else {
            continue;
        };
        found.push((
            n.death_year_num,
            i,
            vec![
                Value::Int(n.id),
                Value::opt_text(n.short_name),
                Value::opt_int(n.death_year_num),
                row[1].clone(),
                row[6].clone(),
            ],
        ));
    }
    found.sort_by_key(|(d, i, _)| (*d, *i));
    let rows: Vec<Row> = found.into_iter().map(|(_, _, r)| r).collect();
    Ok(Out {
        total: rows.len(),
        rows,
    })
}
