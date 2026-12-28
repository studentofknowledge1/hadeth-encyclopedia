//! Judgments on hadiths (في الحكم على الحديث): the scholars, their sayings, the texts they cite and the hadiths they judge.

use std::collections::HashMap;

use rusqlite::Connection;

use crate::criticism::{SayRef, add_ref, same_words};
use crate::filter::Needle;

/// A saying of a scholar about hadiths.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct Judgment {
    pub id: i64,
    pub scholar_id: Option<i64>,
    pub text: Option<String>,
    /// The `ربط` of the judgment's element in its source's text (`<قول ربط="…" نوع="حكم">`, `<نقد_الراوي …>`).
    pub link_id: Option<i64>,
    /// The scholar's name (`judgment_scholar`).
    pub scholar_name: Option<String>,
    /// Where the judgment is said (`judgment_source`), each opening its node with the passage
    /// marked: a passage of a book (العلل للدارقطني ٧/١١١), or, for 15,147 of them (`is_hadith_node`), a hadith of a
    /// hadith book judged after its text, mostly by its compiler (جامع الترمذي ٥/٢٤٧ برقم ٣١٨٥), with its printed
    /// number. One for every judgment in the data.
    pub refs: Vec<SayRef>,
}

/// A scholar who judged hadiths.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
#[schema(as = JudgmentScholar)]
pub struct Scholar {
    pub id: i64,
    pub name: Option<String>,
}

/// The scholars, by id.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn scholars(conn: &Connection) -> rusqlite::Result<Vec<Scholar>> {
    conn.prepare("SELECT id, name FROM judgment_scholar ORDER BY id")?
        .query_map([], |r| {
            Ok(Scholar {
                id: r.get(0)?,
                name: r.get(1)?,
            })
        })?
        .collect()
}

/// One judgment, with its scholar's name and its references (book, part and page, the hadith's number, the passage).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn judgment(conn: &Connection, id: i64) -> rusqlite::Result<Option<Judgment>> {
    Ok(judgments_by_id(conn, &[id])?.pop())
}

/// The judgments with the given ids, each with its scholar's name and its references, in the order of the ids asked
/// (an id asked twice given once; an id with no judgment left out). The scholars' screen reads a page of a scholar's
/// verdicts with it, as «الحكم على الحديث» reads a hadith's.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn judgments_by_id(conn: &Connection, ids: &[i64]) -> rusqlite::Result<Vec<Judgment>> {
    let mut asked: Vec<i64> = Vec::with_capacity(ids.len());
    for &id in ids {
        if !asked.contains(&id) {
            asked.push(id);
        }
    }
    if asked.is_empty() {
        return Ok(Vec::new());
    }
    let marks = vec!["?"; asked.len()].join(",");
    let mut refs: HashMap<i64, Vec<SayRef>> = HashMap::new();
    let mut stmt = conn.prepare(&format!(
        "SELECT s.judgment_id, s.service_node_id, n.book_id, b.title, n.part_num, n.page_num, h.numbering_print1,
                j.link_id
         FROM judgment_source s JOIN judgment j ON j.id = s.judgment_id JOIN node n ON n.id = s.service_node_id
         LEFT JOIN book b ON b.id = n.book_id LEFT JOIN hadith h ON h.node_id = n.id
         WHERE s.judgment_id IN ({marks}) ORDER BY s.judgment_id, n.book_id, s.service_node_id"
    ))?;
    for row in stmt.query_map(rusqlite::params_from_iter(asked.iter()), |r| {
        Ok((r.get::<_, i64>(0)?, SayRef::read(r, 1)?))
    })? {
        let (id, r) = row?;
        add_ref(refs.entry(id).or_default(), r);
    }
    let mut found: HashMap<i64, Judgment> = HashMap::with_capacity(asked.len());
    let mut stmt = conn.prepare(&format!(
        "SELECT j.id, j.scholar_id, t(j.text), j.link_id, s.name
         FROM judgment j LEFT JOIN judgment_scholar s ON s.id = j.scholar_id WHERE j.id IN ({marks})"
    ))?;
    for row in stmt.query_map(rusqlite::params_from_iter(asked.iter()), |r| {
        Ok(Judgment {
            id: r.get(0)?,
            scholar_id: r.get(1)?,
            text: r.get(2)?,
            link_id: r.get(3)?,
            scholar_name: r
                .get::<_, Option<String>>(4)?
                .map(|n| n.trim().to_owned())
                .filter(|n| !n.is_empty()),
            refs: Vec::new(),
        })
    })? {
        let mut j = row?;
        j.refs = refs.remove(&j.id).unwrap_or_default();
        found.insert(j.id, j);
    }
    Ok(asked.iter().filter_map(|id| found.remove(id)).collect())
}

/// A judgment on a hadith as shown: the judgments of its scholar on the hadith whose words are the same
/// ([`same_words`]: the same verdict quoted in several books) once, with all their references.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct ShownJudgment {
    /// The judgments shown as this one, ascending; the first's words kept.
    pub judgment_ids: Vec<i64>,
    pub text: Option<String>,
    /// Where it is said, one per node, in the judgments' order (see [`Judgment::refs`]).
    pub refs: Vec<SayRef>,
}

/// A scholar's judgments on a hadith.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct JudgmentGroup {
    pub scholar_id: Option<i64>,
    /// The scholar's name; none when the data has no name (never, in the data of December 2026).
    pub scholar_name: Option<String>,
    pub judgments: Vec<ShownJudgment>,
}

/// The judgments on a hadith by scholar, as «الحكم على الحديث» shows them: the scholars in the order of their first
/// judgment, each judgment with where it is said; a scholar's same words said in several places once, with every
/// reference. A judgment the data ties to the hadith twice (840 rows) counts once.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn judgments_by_scholar(
    conn: &Connection,
    hadith_id: i64,
) -> rusqlite::Result<Vec<JudgmentGroup>> {
    let mut refs: HashMap<i64, Vec<SayRef>> = HashMap::new();
    let mut stmt = conn.prepare(
        "SELECT s.judgment_id, s.service_node_id, n.book_id, b.title, n.part_num, n.page_num, hd.numbering_print1,
                j.link_id
         FROM (SELECT DISTINCT judgment_id FROM judgment_hadith WHERE hadith_id = ?1) jh
         JOIN judgment_source s ON s.judgment_id = jh.judgment_id JOIN judgment j ON j.id = s.judgment_id
         JOIN node n ON n.id = s.service_node_id LEFT JOIN book b ON b.id = n.book_id
         LEFT JOIN hadith hd ON hd.node_id = n.id
         ORDER BY s.judgment_id, n.book_id, s.service_node_id",
    )?;
    for row in stmt.query_map([hadith_id], |r| {
        Ok((r.get::<_, i64>(0)?, SayRef::read(r, 1)?))
    })? {
        let (id, r) = row?;
        add_ref(refs.entry(id).or_default(), r);
    }
    let mut groups: Vec<JudgmentGroup> = Vec::new();
    let mut stmt = conn.prepare(
        "SELECT j.id, j.scholar_id, t(j.text), s.name
         FROM (SELECT DISTINCT judgment_id FROM judgment_hadith WHERE hadith_id = ?1) jh
         JOIN judgment j ON j.id = jh.judgment_id LEFT JOIN judgment_scholar s ON s.id = j.scholar_id
         ORDER BY j.id",
    )?;
    let rows = stmt.query_map([hadith_id], |r| {
        Ok((
            r.get::<_, i64>(0)?,
            r.get::<_, Option<i64>>(1)?,
            r.get::<_, Option<String>>(2)?,
            r.get::<_, Option<String>>(3)?,
        ))
    })?;
    for row in rows {
        let (id, scholar_id, text, name) = row?;
        let at = match groups.iter().position(|g| g.scholar_id == scholar_id) {
            Some(at) => at,
            None => {
                groups.push(JudgmentGroup {
                    scholar_id,
                    scholar_name: name.map(|n| n.trim().to_owned()).filter(|n| !n.is_empty()),
                    judgments: Vec::new(),
                });
                groups.len() - 1
            }
        };
        let own = refs.remove(&id).unwrap_or_default();
        let shown = &mut groups[at].judgments;
        let same = shown.iter_mut().find(|s| match (&s.text, &text) {
            (Some(a), Some(b)) => same_words(a, b),
            _ => false,
        });
        match same {
            Some(s) => {
                s.judgment_ids.push(id);
                for r in own {
                    add_ref(&mut s.refs, r);
                }
            }
            None => shown.push(ShownJudgment {
                judgment_ids: vec![id],
                text,
                refs: own,
            }),
        }
    }
    Ok(groups)
}

/// The ids of the judgments of a hadith, one per row.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn judgment_ids_of_hadith(conn: &Connection, hadith_id: i64) -> rusqlite::Result<Vec<i64>> {
    conn.prepare(
        "SELECT judgment_id FROM judgment_hadith WHERE hadith_id = ?1 ORDER BY judgment_id",
    )?
    .query_map([hadith_id], |r| r.get(0))?
    .collect()
}

/// A hadith with the verdict a scholar gave it: (hadith id, the judgment's id, the verdict).
pub type Verdict = (i64, i64, Option<String>);

/// A page of a scholar's verdicts: how many the filter finds in all, and the page's.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct VerdictPage {
    pub total: usize,
    pub verdicts: Vec<Verdict>,
}

/// A page of the hadiths a scholar judged, each with his verdict and its judgment, in the order of the hadith (a
/// judgment the data ties to several hadiths once for each): those whose verdict the filter finds (the window's rule,
/// [`Needle`]; all for an empty one), from the `offset`th, at most `limit`, with how many it finds. Only the page's
/// verdicts are decoded without a filter; with one, the scholar's judgments are each decoded and folded once (الدارقطني:
/// 5,184 judgments for 39,006 rows).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn verdicts_of_scholar(
    conn: &Connection,
    scholar_id: i64,
    filter: &Needle,
    offset: usize,
    limit: usize,
) -> rusqlite::Result<VerdictPage> {
    let mut found: Option<HashMap<i64, Option<String>>> = None;
    if !filter.is_empty() {
        let mut stmt =
            conn.prepare_cached("SELECT id, t(text) FROM judgment WHERE scholar_id = ?1")?;
        let mut texts = HashMap::new();
        for row in stmt.query_map([scholar_id], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, Option<String>>(1)?))
        })? {
            let (id, text) = row?;
            if text.as_deref().is_some_and(|t| filter.finds(t)) {
                texts.insert(id, text);
            }
        }
        if texts.is_empty() {
            return Ok(VerdictPage::default());
        }
        found = Some(texts);
    }
    // sorted here: SQLite's sort of al-Daraqutni's 39,006 rows took 7 of the query's 12 ms, this one under 1
    let mut rows: Vec<(i64, i64)> = Vec::new();
    let mut stmt = conn.prepare_cached(
        "SELECT h.hadith_id, j.id FROM judgment j JOIN judgment_hadith h ON h.judgment_id = j.id
         WHERE j.scholar_id = ?1",
    )?;
    for row in stmt.query_map([scholar_id], |r| {
        Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?))
    })? {
        let (hadith, judgment) = row?;
        if found.as_ref().is_none_or(|f| f.contains_key(&judgment)) {
            rows.push((hadith, judgment));
        }
    }
    rows.sort_unstable();
    let total = rows.len();
    let page = &rows[offset.min(total)..offset.saturating_add(limit).min(total)];
    let texts = match found {
        Some(texts) => texts,
        None => texts_of(conn, page)?,
    };
    let verdicts = page
        .iter()
        .map(|&(hadith, judgment)| {
            let text = texts.get(&judgment).cloned().flatten();
            (hadith, judgment, text)
        })
        .collect();
    Ok(VerdictPage { total, verdicts })
}

/// The verdicts of the page's judgments, by judgment.
fn texts_of(
    conn: &Connection,
    page: &[(i64, i64)],
) -> rusqlite::Result<HashMap<i64, Option<String>>> {
    let mut ids: Vec<i64> = page.iter().map(|&(_, j)| j).collect();
    ids.sort_unstable();
    ids.dedup();
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let marks = vec!["?"; ids.len()].join(",");
    conn.prepare(&format!(
        "SELECT id, t(text) FROM judgment WHERE id IN ({marks})"
    ))?
    .query_map(rusqlite::params_from_iter(ids.iter()), |r| {
        Ok((r.get(0)?, r.get(1)?))
    })?
    .collect()
}
