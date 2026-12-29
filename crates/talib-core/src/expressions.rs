//! Expressions of the terminology («المصطلحات» in the app): the topics, the sayings of scholars about them, and the texts that
//! show each topic (HadithExpressions*), and the controversies of a hadith (HadithControversial*).

use rusqlite::Connection;

use crate::criticism::SayRef;
use crate::markup_index;

/// A topic (node of the expression tree) with the text a scholar's saying is about, one per (node, text).
pub fn topics_of_scholar(
    conn: &Connection,
    scholar_id: i64,
) -> rusqlite::Result<Vec<(i64, Option<String>)>> {
    conn.prepare(
        "SELECT DISTINCT s.topic_node_id, t(t.text) FROM expression_saying s
         JOIN expression_topic t ON t.node_id = s.topic_node_id
         WHERE s.scholar_id = ?1 ORDER BY s.topic_node_id",
    )?
    .query_map([scholar_id], |r| Ok((r.get(0)?, r.get(1)?)))?
    .collect()
}

/// A saying of a scholar about a topic of the hadith sciences, with where it is said.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
#[schema(as = TopicSaying)]
pub struct Saying {
    pub topic_node_id: i64,
    pub scholar_id: i64,
    pub text: Option<String>,
    /// The node of the book that holds the saying, and the `ربط` of its passage there.
    pub service_node_id: i64,
    pub link_id: Option<i64>,
    /// Where it is said (the text node `service_node_id`): the book, the
    /// part and page and the passage to mark (the critics' sayings' shape). One for every saying in the data (269);
    /// none when the node is missing.
    pub refs: Vec<SayRef>,
}

/// The sayings of a scholar about one topic, each with its reference, in id order of the service.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn sayings(
    conn: &Connection,
    topic_node: i64,
    scholar_id: i64,
) -> rusqlite::Result<Vec<Saying>> {
    conn.prepare(
        "SELECT e.topic_node_id, e.scholar_id, t(e.text), e.service_node_id, e.link_id,
                n.id, n.book_id, b.title, n.part_num, n.page_num, h.numbering_print1, e.link_id
         FROM expression_saying e LEFT JOIN node n ON n.id = e.service_node_id LEFT JOIN book b ON b.id = n.book_id
         LEFT JOIN hadith h ON h.node_id = n.id
         WHERE e.topic_node_id = ?1 AND e.scholar_id = ?2 ORDER BY e.service_node_id, e.link_id",
    )?
    .query_map([topic_node, scholar_id], |r| {
        let found: Option<i64> = r.get(5)?;
        Ok(Saying {
            topic_node_id: r.get(0)?,
            scholar_id: r.get(1)?,
            text: r.get(2)?,
            service_node_id: r.get(3)?,
            link_id: r.get(4)?,
            refs: match found {
                Some(_) => vec![SayRef::read(r, 5)?],
                None => Vec::new(),
            },
        })
    })?
    .collect()
}

/// The scholars who have sayings about a topic of the hadith sciences, with how many, in id order.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn scholars_of_topics(conn: &Connection) -> rusqlite::Result<Vec<(i64, i64)>> {
    conn.prepare("SELECT scholar_id, COUNT(*) FROM expression_saying WHERE scholar_id IS NOT NULL GROUP BY scholar_id ORDER BY scholar_id")?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect()
}

/// The element that encloses what a book says a term is: `<شرح_مصطلح ربط=" 54 ">`, a list of terms.
const DEFINITION_TAG: &str = "شرح_مصطلح";

/// The texts of a topic, each once, in id order: those the data lists for it, and those whose markup defines it (the
/// list lacks 93 of these, over 55 topics).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn hits(conn: &Connection, topic_node: i64) -> rusqlite::Result<Vec<i64>> {
    let mut nodes: Vec<i64> = conn
        .prepare("SELECT hit_id FROM expression_hit WHERE topic_node_id = ?1")?
        .query_map([topic_node], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    for in_list in [false, true] {
        nodes.extend(markup_index::nodes(
            conn,
            DEFINITION_TAG,
            in_list,
            topic_node,
        )?);
    }
    nodes.sort_unstable();
    nodes.dedup();
    Ok(nodes)
}

/// The service texts a controversy of a hadith points to (distinct, in id order).
pub fn controversy_services(conn: &Connection, topic_node: i64) -> rusqlite::Result<Vec<i64>> {
    conn.prepare("SELECT DISTINCT service_node_id FROM controversy_service WHERE topic_node_id = ?1 ORDER BY service_node_id")?
        .query_map([topic_node], |r| r.get(0))?
        .collect()
}
