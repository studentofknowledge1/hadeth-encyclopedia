//! Plain lists (proverbs, matn dates, index entries, the terms of criticism, lexicon descriptions,
//! compound matns), each read in the order its screen shows.

use std::collections::HashMap;

use rusqlite::Connection;

use crate::filter::{Needle, fold};

/// What the texts hold is numbered from their book: 77000031 is in book 77.
const IDS_OF_A_BOOK: i64 = 1_000_000;

/// The proverbs, in id order.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn proverbs(conn: &Connection) -> rusqlite::Result<Vec<(i64, Option<String>)>> {
    conn.prepare("SELECT id, t(text) FROM proverb ORDER BY id")?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect()
}

/// The text each proverb stands in: its id is no node's, but the link of its words there (`<متن ربط="77000031">`).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn proverb_nodes(conn: &Connection) -> rusqlite::Result<HashMap<i64, i64>> {
    let mut texts = conn.prepare(
        "SELECT n.id, t(n.content) FROM node n
         WHERE n.book_id IN (SELECT DISTINCT id / ?1 FROM proverb) AND n.content IS NOT NULL ORDER BY n.id",
    )?;
    let mut rows = texts.query([IDS_OF_A_BOOK])?;
    let mut nodes = HashMap::new();
    while let Some(r) = rows.next()? {
        let (node, text): (i64, String) = (r.get(0)?, r.get(1)?);
        for part in text.split("<متن ربط=\"").skip(1) {
            let id = part.split('"').next().and_then(|v| v.parse().ok());
            if let Some(id) = id {
                nodes.entry(id).or_insert(node);
            }
        }
    }
    Ok(nodes)
}

/// A term of criticism: (id, text, sort, is it a softened term).
pub type JarhTerm = (i64, Option<String>, Option<i64>, Option<bool>);

/// Every term of criticism, in id order.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn jarh_terms(conn: &Connection) -> rusqlite::Result<Vec<JarhTerm>> {
    conn.prepare("SELECT id, text, sort, is_taqrib FROM jarh_term ORDER BY id")?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
        .collect()
}

/// A lexicon entry's description: (lexicon id as text; item id; service node id).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn lexicon_descriptions(conn: &Connection) -> rusqlite::Result<Vec<(String, i64, i64)>> {
    conn.prepare("SELECT lexicon_id, item_id, service_node_id FROM lexicon_description ORDER BY lexicon_id, item_id, service_node_id")?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
        .collect()
}

/// The texts of المتون المجمعة as its search looks in them, each with its book's title, folded once
/// ([`crate::filter::fold`]).
#[derive(Debug, Default)]
pub struct CompoundTexts(Vec<(i64, Box<str>)>);

impl CompoundTexts {
    /// Reads them (16,525 texts).
    ///
    /// # Errors
    /// [`rusqlite::Error`] when reading fails.
    pub fn read(conn: &Connection) -> rusqlite::Result<Self> {
        let mut stmt = conn.prepare(
            "SELECT n.id, b.title, t(n.content) FROM node n JOIN book b ON b.id = n.book_id
             WHERE n.id IN (SELECT hadith_id FROM compound_matn) ORDER BY n.id",
        )?;
        let mut rows = stmt.query([])?;
        let mut texts = Vec::new();
        while let Some(r) = rows.next()? {
            let mut text = r.get::<_, Option<String>>(1)?.unwrap_or_default();
            text.push('\n');
            // the words alone: a tag's name and values are no words of the text
            for part in r.get_ref(2)?.as_str_or_null()?.unwrap_or("").split('<') {
                text.push_str(part.split_once('>').map_or(part, |(_, words)| words));
            }
            texts.push((r.get(0)?, fold(&text).into()));
        }
        Ok(Self(texts))
    }

    /// The hadiths whose text, with its book's title, has every word typed, ascending; all of them for a blank.
    #[must_use]
    pub fn find(&self, typed: &str) -> Vec<i64> {
        let needle = Needle::new(typed);
        self.0
            .iter()
            .filter(|(_, text)| needle.finds_folded(text))
            .map(|(id, _)| *id)
            .collect()
    }
}

/// The hadith that have a compound matn, ascending (the list of المتون المجمعة).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn compound_hadith(conn: &Connection) -> rusqlite::Result<Vec<i64>> {
    conn.prepare("SELECT DISTINCT hadith_id FROM compound_matn WHERE hadith_id IS NOT NULL ORDER BY hadith_id")?
        .query_map([], |r| r.get(0))?
        .collect()
}
