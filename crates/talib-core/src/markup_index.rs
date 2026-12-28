//! The attribute index of the inline markup (schema version 4): which nodes carry an element
//! `<tag ربط="…">` naming a link, and which hadith nodes carry a number (`<رقم_حديث نوع="…">`) containing a word.
//!
//! Both are derivations of `node.content`: [`build`] computes them from the parsed markup (content.db stores the
//! result; [`check`], run by `talib-cli check`, recomputes it and compares byte for byte); [`nodes`] and
//! [`hadith_numbered`] read them.
//!
//! `markup_link` also carries the forms of a narrator's name: a `<راوي ربط="N" اسم="F">` of a hadith node is a row
//! under the tag [`name_form_tag`]`(F)` (`راوي اسم=F`) and the link N, so the hadiths where his name has a form are
//! read from the index ([`name_form_nodes`]) instead of from every text that names him.

use std::collections::BTreeMap;

use rusqlite::{Connection, OptionalExtension};
use thiserror::Error;

use crate::markup;
use crate::packed::{self, PackError};

/// The elements whose `ربط` is indexed: the ones a search of all the texts names, and the tags of the
/// indexes of names and poetry (`index_kind.tag`), whose places a click on a name in a text asks for.
pub const INDEXED_TAGS: [&str; 16] = [
    "راوي",
    "علم_مكان",
    "غريب",
    "آية",
    "قراءة",
    "مصطلح",
    "مصطلح_صيغ",
    "مصطلح_متون",
    "مصطلح_علل",
    "شرح_مصطلح",
    "علم_رجل",
    "علم_نساء",
    "علم_نبي",
    "علم_شعراء",
    "علم_أوائل",
    "شعر",
];

/// The start of the tag under which `markup_link` keeps a form of a narrator's name: `<راوي ربط="N" اسم="F">` is
/// indexed as `راوي ربط="N"` is, and again under the tag `راوي اسم=F` (the form exactly as the markup writes it), the
/// link N. No element is named so (an element's name has no space), so these rows meet no tag of [`INDEXED_TAGS`].
pub const NAME_FORM_TAG: &str = "راوي اسم=";

/// The tag of `markup_link` under which the hadith nodes whose markup gives a narrator's name the form `shape`
/// (`<راوي ربط="N" اسم="shape">`) are kept, the link being the narrator.
#[must_use]
pub fn name_form_tag(shape: &str) -> String {
    format!("{NAME_FORM_TAG}{shape}")
}

/// The numbering a hadith number's `نوع` names: 1 the publisher's, 2 the printed edition's, 3 the second printing's.
#[must_use]
pub fn number_kind(name: &str) -> Option<i64> {
    match name {
        "حرف" => Some(1),
        "مطبوع" => Some(2),
        "طبعة_ثانية" => Some(3),
        _ => None,
    }
}

/// Why an index cannot be built.
#[derive(Debug, Error)]
pub enum BuildError {
    #[error("node {node}: {source}")]
    Markup {
        node: i64,
        source: markup::MarkupError,
    },
    #[error("node {node}: <{tag} ربط=\"{value}\"> is neither a number nor a list of numbers")]
    LinkForm {
        node: i64,
        tag: String,
        value: String,
    },
    #[error("node {node}: <رقم_حديث نوع=\"{kind}\"> has an unknown kind")]
    NumberKind { node: i64, kind: String },
    #[error(transparent)]
    Pack(#[from] PackError),
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
}

/// Rows of a derived table: the key and the packed node list.
type Rows<K> = Vec<(K, Vec<u8>)>;

/// The two derived tables, ready to store: rows ordered by key, the node lists packed.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Index {
    /// `(tag, in_list, link)` -> packed nodes.
    pub links: Rows<(String, bool, i64)>,
    /// `(kind, token)` -> packed nodes.
    pub numbers: Rows<(i64, String)>,
}

/// The links of an `ربط` value: a bare integer (`in_list` false) or the items of a space-padded list (`in_list` true).
fn links_of(value: &str) -> Option<(bool, Vec<i64>)> {
    if value.trim().is_empty() {
        return Some((true, Vec::new()));
    }
    if value == value.trim() {
        return value.parse().ok().map(|v| (false, vec![v]));
    }
    let items: Option<Vec<i64>> = value.split_whitespace().map(|v| v.parse().ok()).collect();
    items.map(|v| (true, v))
}

/// The index being built, one node at a time.
#[derive(Default)]
struct Builder {
    links: BTreeMap<(String, bool, i64), Vec<i64>>,
    numbers: BTreeMap<(i64, String), Vec<i64>>,
}

impl Builder {
    fn add(&mut self, node: i64, content: &str, is_hadith: bool) -> Result<(), BuildError> {
        if !content.contains('<') {
            return Ok(());
        }
        let elements =
            markup::parse(content).map_err(|source| BuildError::Markup { node, source })?;
        for e in &elements {
            if INDEXED_TAGS.contains(&e.tag.as_str())
                && let Some(value) = e.attrs.get("ربط")
            {
                let (in_list, items) = links_of(value).ok_or_else(|| BuildError::LinkForm {
                    node,
                    tag: e.tag.clone(),
                    value: value.clone(),
                })?;
                // the form of a narrator's name, in the hadith texts (where the markup gives it)
                let form = (is_hadith && e.tag == "راوي")
                    .then(|| e.attrs.get("اسم"))
                    .flatten()
                    .map(|shape| name_form_tag(shape));
                for link in items {
                    self.links
                        .entry((e.tag.clone(), in_list, link))
                        .or_default()
                        .push(node);
                    if let Some(form) = &form {
                        self.links
                            .entry((form.clone(), in_list, link))
                            .or_default()
                            .push(node);
                    }
                }
            }
            if is_hadith && e.tag == "رقم_حديث" {
                let kind = e.kind().unwrap_or_default();
                let k = number_kind(kind).ok_or_else(|| BuildError::NumberKind {
                    node,
                    kind: kind.to_owned(),
                })?;
                for token in crate::search::lexical::index_words(&e.text) {
                    self.numbers.entry((k, token)).or_default().push(node);
                }
            }
        }
        Ok(())
    }

    fn finish(self) -> Result<Index, BuildError> {
        fn pack<K: Ord>(map: BTreeMap<K, Vec<i64>>) -> Result<Rows<K>, BuildError> {
            map.into_iter()
                .map(|(k, mut v)| {
                    v.sort_unstable();
                    v.dedup();
                    Ok((k, packed::pack_ids(&v)?))
                })
                .collect()
        }
        Ok(Index {
            links: pack(self.links)?,
            numbers: pack(self.numbers)?,
        })
    }
}

/// Builds the index of nodes given as `(id, content, is a hadith node)`, in any order.
///
/// # Errors
/// [`BuildError`] when a cell is not well-formed markup, an indexed `ربط` has another form than a number or a list of
/// numbers, or a hadith number has an unknown kind: a new data release cannot silently fall out of the index.
pub fn build<'a>(
    nodes: impl IntoIterator<Item = (i64, &'a str, bool)>,
) -> Result<Index, BuildError> {
    let mut b = Builder::default();
    for (node, content, is_hadith) in nodes {
        b.add(node, content, is_hadith)?;
    }
    b.finish()
}

/// Builds the index from the text of every node of a `content.db` (`t()` must be registered on the connection, see
/// [`crate::content::register_text_function`]). The rows are read one at a time: the corpus text is never held whole.
///
/// # Errors
/// [`BuildError`] as [`build`]; [`BuildError::Sql`] when reading fails.
pub fn build_from_db(conn: &Connection) -> Result<Index, BuildError> {
    let mut stmt = conn.prepare(
        "SELECT n.id, t(n.content), h.node_id IS NOT NULL FROM node n LEFT JOIN hadith h ON h.node_id = n.id
         WHERE n.content IS NOT NULL ORDER BY n.id",
    )?;
    let mut rows = stmt.query([])?;
    let mut b = Builder::default();
    while let Some(r) = rows.next()? {
        let content: Option<String> = r.get(1)?;
        b.add(r.get(0)?, content.as_deref().unwrap_or_default(), r.get(2)?)?;
    }
    b.finish()
}

/// Stores the index in the two tables (empty before); the shipped content.db has them filled, so only tests write.
#[cfg(test)]
fn store(conn: &Connection, index: &Index) -> rusqlite::Result<()> {
    conn.execute_batch("BEGIN")?;
    {
        let mut ins = conn.prepare(
            "INSERT INTO markup_link (tag, in_list, link, nodes) VALUES (?1, ?2, ?3, ?4)",
        )?;
        for ((tag, in_list, link), nodes) in &index.links {
            ins.execute(rusqlite::params![tag, in_list, link, nodes])?;
        }
        let mut ins =
            conn.prepare("INSERT INTO hadith_number (kind, token, nodes) VALUES (?1, ?2, ?3)")?;
        for ((kind, token), nodes) in &index.numbers {
            ins.execute(rusqlite::params![kind, token, nodes])?;
        }
    }
    conn.execute_batch("COMMIT")
}

/// The index as stored, rows in key order.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn stored(conn: &Connection) -> rusqlite::Result<Index> {
    let links = conn
        .prepare("SELECT tag, in_list, link, nodes FROM markup_link ORDER BY tag, in_list, link")?
        .query_map([], |r| Ok(((r.get(0)?, r.get(1)?, r.get(2)?), r.get(3)?)))?
        .collect::<Result<_, _>>()?;
    let numbers = conn
        .prepare("SELECT kind, token, nodes FROM hadith_number ORDER BY kind, token")?
        .query_map([], |r| Ok(((r.get(0)?, r.get(1)?), r.get(2)?)))?
        .collect::<Result<_, _>>()?;
    Ok(Index { links, numbers })
}

/// Compares the stored tables with the index rebuilt from the markup of every node (the verifier's proof, byte for
/// byte). Returns one line per difference: a row missing, a row that should not be there, or a different list.
///
/// # Errors
/// [`BuildError`] as [`build_from_db`].
pub fn check(conn: &Connection) -> Result<Vec<String>, BuildError> {
    let built = build_from_db(conn)?;
    let stored = stored(conn)?;
    let mut problems = Vec::new();
    diff("markup_link", &built.links, &stored.links, &mut problems);
    diff(
        "hadith_number",
        &built.numbers,
        &stored.numbers,
        &mut problems,
    );
    Ok(problems)
}

fn diff<K: Ord + std::fmt::Debug>(
    table: &str,
    built: &[(K, Vec<u8>)],
    stored: &[(K, Vec<u8>)],
    out: &mut Vec<String>,
) {
    let want: BTreeMap<&K, &Vec<u8>> = built.iter().map(|(k, v)| (k, v)).collect();
    let have: BTreeMap<&K, &Vec<u8>> = stored.iter().map(|(k, v)| (k, v)).collect();
    for (k, v) in &want {
        match have.get(k) {
            None => out.push(format!("{table}: row {k:?} is missing")),
            Some(h) if h != v => out.push(format!("{table}: row {k:?} holds another list")),
            Some(_) => {}
        }
    }
    for k in have.keys().filter(|k| !want.contains_key(*k)) {
        out.push(format!("{table}: row {k:?} should not exist"));
    }
}

/// The nodes that carry `<tag ربط="link">` (`in_list` false) or a list containing `link` (`in_list` true), ascending;
/// without those where the word is no name of the man ([`crate::not_names`]).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails; a damaged list is reported as a conversion failure.
pub fn nodes(conn: &Connection, tag: &str, in_list: bool, link: i64) -> rusqlite::Result<Vec<i64>> {
    let blob: Option<Vec<u8>> = conn
        .query_row(
            "SELECT nodes FROM markup_link WHERE tag = ?1 AND in_list = ?2 AND link = ?3",
            rusqlite::params![tag, in_list, link],
            |r| r.get(0),
        )
        .optional()?;
    let mut nodes = unpack(blob)?;
    crate::not_names::strike(tag, link, &mut nodes);
    Ok(nodes)
}

/// The hadith nodes whose markup names a narrator in one of the written shapes given
/// (`<راوي ربط="narrator_id" اسم="shape">`), each once, ascending: read from the rows of [`name_form_tag`], one lookup
/// per shape, no text read.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails; a damaged list is reported as a conversion failure.
pub fn name_form_nodes<S: AsRef<str>>(
    conn: &Connection,
    narrator_id: i64,
    shapes: &[S],
) -> rusqlite::Result<Vec<i64>> {
    let mut out = Vec::new();
    for shape in shapes {
        out.extend(nodes(
            conn,
            &name_form_tag(shape.as_ref()),
            false,
            narrator_id,
        )?);
    }
    out.sort_unstable();
    out.dedup();
    Ok(out)
}

/// The runs of hadith nodes in an ascending list of node ids, a run per stretch of one book: `(book id, the run's
/// range in the list)`, in the list's order (a book whose run is broken by a node missing from `node` comes twice).
///
/// The node ids of a book are contiguous and the list is ascending, so each book is one run of the list: find where a
/// run ends by bisection (about 14 lookups per book instead of one per node). A node missing from `node` is passed
/// over. Only the first node of a run is asked whether it is a hadith node: the nodes of one book in a narrator's
/// list are all hadith nodes or none (`markup_index_real.rs` checks both facts on the real data).
fn hadith_runs(
    conn: &Connection,
    list: &[i64],
) -> rusqlite::Result<Vec<(i64, std::ops::Range<usize>)>> {
    let mut book_of = conn.prepare_cached("SELECT book_id FROM node WHERE id = ?1")?;
    let mut is_hadith = conn.prepare_cached("SELECT 1 FROM hadith WHERE node_id = ?1")?;
    let mut runs = Vec::new();
    let mut i = 0;
    while i < list.len() {
        let book: Option<i64> = book_of.query_row([list[i]], |r| r.get(0)).optional()?;
        let Some(book) = book else {
            i += 1;
            continue;
        };
        let (mut lo, mut hi) = (i, list.len() - 1);
        while lo < hi {
            let mid = (lo + hi).div_ceil(2);
            let b: Option<i64> = book_of.query_row([list[mid]], |r| r.get(0)).optional()?;
            if b == Some(book) {
                lo = mid;
            } else {
                hi = mid - 1;
            }
        }
        if is_hadith
            .query_row([list[i]], |_| Ok(()))
            .optional()?
            .is_some()
        {
            runs.push((book, i..lo + 1));
        }
        i = lo + 1;
    }
    Ok(runs)
}

/// The books of the hadith nodes in an ascending list of node ids: `(book id, title, how many of the list's hadith
/// nodes are of the book)`, ordered by book id (see [`hadith_runs`]).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn books_of_nodes(
    conn: &Connection,
    list: &[i64],
) -> rusqlite::Result<Vec<(i64, Option<String>, i64)>> {
    let mut counts: BTreeMap<i64, i64> = BTreeMap::new();
    for (book, run) in hadith_runs(conn, list)? {
        *counts.entry(book).or_default() += i64::try_from(run.len()).unwrap_or(i64::MAX);
    }
    let mut title = conn.prepare_cached("SELECT title FROM book WHERE id = ?1")?;
    counts
        .into_iter()
        .map(|(book, n)| {
            Ok((
                book,
                title.query_row([book], |r| r.get(0)).optional()?.flatten(),
                n,
            ))
        })
        .collect()
}

/// The books in which a narrator is named in the hadith texts (`<راوي ربط="N">`): `(book id, title, hadith count)`,
/// ordered by book id (`RawiBooks(N)` and `Attributes(راوي,ربط="N") group by bookid`).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails; a damaged list is reported as a conversion failure.
pub fn narrator_books(
    conn: &Connection,
    narrator_id: i64,
) -> rusqlite::Result<Vec<(i64, Option<String>, i64)>> {
    books_of_nodes(conn, &nodes(conn, "راوي", false, narrator_id)?)
}

/// The hadith nodes whose text names a narrator (`<راوي ربط="N">`), ascending: the nodes [`narrator_books`] counts.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails; a damaged list is reported as a conversion failure.
pub fn narrator_text_hadiths(conn: &Connection, narrator_id: i64) -> rusqlite::Result<Vec<i64>> {
    let list = nodes(conn, "راوي", false, narrator_id)?;
    let mut out = Vec::new();
    for (_, run) in hadith_runs(conn, &list)? {
        out.extend_from_slice(&list[run]);
    }
    Ok(out)
}

/// The hadith nodes of one book that name a narrator in their text (`<راوي ربط="N">`), ascending: the very nodes
/// [`narrator_books`] counts for that book, so there are as many as its count (none for a book it does not list).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails; a damaged list is reported as a conversion failure.
pub fn narrator_hadiths_in_book(
    conn: &Connection,
    narrator_id: i64,
    book_id: i64,
) -> rusqlite::Result<Vec<i64>> {
    nodes_in_book(conn, &nodes(conn, "راوي", false, narrator_id)?, book_id)
}

/// The hadith nodes of one book in an ascending list of node ids, ascending: the ones [`books_of_nodes`] counts for
/// that book (none for a book it does not give).
///
/// The book's node ids are contiguous, so its nodes in the list are one run; any node of the book (one index seek)
/// splits the list where that run lies, and two bisections find its ends (about 30 lookups by id, whatever the list's
/// length). As in [`hadith_runs`], the first node of the run says whether the run is of hadith nodes.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn nodes_in_book(conn: &Connection, list: &[i64], book_id: i64) -> rusqlite::Result<Vec<i64>> {
    let Some(anchor) = conn
        .query_row(
            "SELECT id FROM node WHERE book_id = ?1 LIMIT 1",
            [book_id],
            |r| r.get::<_, i64>(0),
        )
        .optional()?
    else {
        return Ok(Vec::new());
    };
    let mut book_of = conn.prepare_cached("SELECT book_id FROM node WHERE id = ?1")?;
    let mut in_book = |node: i64| -> rusqlite::Result<bool> {
        Ok(book_of
            .query_row([node], |r| r.get::<_, Option<i64>>(0))
            .optional()?
            .flatten()
            == Some(book_id))
    };
    // the list is: nodes before the book (all below the anchor), the book's run, nodes after it (all above)
    let start = first_false(list.len(), |i| Ok(list[i] < anchor && !in_book(list[i])?))?;
    let end = first_false(list.len(), |i| Ok(list[i] < anchor || in_book(list[i])?))?;
    if start >= end
        || conn
            .query_row(
                "SELECT 1 FROM hadith WHERE node_id = ?1",
                [list[start]],
                |_| Ok(()),
            )
            .optional()?
            .is_none()
    {
        return Ok(Vec::new());
    }
    Ok(list[start..end].to_vec())
}

/// The hadith nodes of some books in an ascending list of node ids, ascending: [`nodes_in_book`] for each (a scope
/// of the user's, a few tens of lookups a book).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn nodes_in_books(
    conn: &Connection,
    list: &[i64],
    books: &[i64],
) -> rusqlite::Result<Vec<i64>> {
    let mut books = books.to_vec();
    books.sort_unstable();
    books.dedup();
    let mut out = Vec::new();
    for book in books {
        out.extend(nodes_in_book(conn, list, book)?);
    }
    out.sort_unstable();
    Ok(out)
}

/// The first index of `0..len` where `holds` is false, `holds` being true up to some index and false after it.
fn first_false(
    len: usize,
    mut holds: impl FnMut(usize) -> rusqlite::Result<bool>,
) -> rusqlite::Result<usize> {
    let (mut lo, mut hi) = (0, len);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if holds(mid)? {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    Ok(lo)
}

/// The hadith nodes of one book whose number of the kind contains a word.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn hadith_numbered_in_book(
    conn: &Connection,
    kind: i64,
    token: &str,
    book_id: i64,
) -> rusqlite::Result<Vec<i64>> {
    let mut book_of = conn.prepare("SELECT book_id FROM node WHERE id = ?1")?;
    let mut out = Vec::new();
    for node in hadith_numbered(conn, kind, token)? {
        if book_of
            .query_row([node], |r| r.get::<_, i64>(0))
            .optional()?
            == Some(book_id)
        {
            out.push(node);
        }
    }
    Ok(out)
}

/// The hadith nodes whose number of the given kind (see [`number_kind`]) contains the word `token` (letters, as
/// [`crate::search::lexical::index_words`] cuts them), ascending.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails; a damaged list is reported as a conversion failure.
fn hadith_numbered(conn: &Connection, kind: i64, token: &str) -> rusqlite::Result<Vec<i64>> {
    let blob: Option<Vec<u8>> = conn
        .query_row(
            "SELECT nodes FROM hadith_number WHERE kind = ?1 AND token = ?2",
            rusqlite::params![kind, token],
            |r| r.get(0),
        )
        .optional()?;
    unpack(blob)
}

fn unpack(blob: Option<Vec<u8>>) -> rusqlite::Result<Vec<i64>> {
    match blob {
        None => Ok(Vec::new()),
        Some(b) => packed::unpack_ids(&b).map_err(|e| {
            rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Blob, Box::new(e))
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(index: &Index, tag: &str, in_list: bool, link: i64) -> Vec<i64> {
        let blob = &index
            .links
            .iter()
            .find(|(k, _)| k.0 == tag && k.1 == in_list && k.2 == link)
            .expect("row")
            .1;
        packed::unpack_ids(blob).unwrap()
    }

    #[test]
    fn bare_and_listed_links_are_kept_apart() {
        let a = r#"<راوي اسم="x" ربط="3919">س</راوي>"#;
        let b = r#"<مصطلح_صيغ ربط=" 110 54 "><صيغة_تحديث>حدثنا</صيغة_تحديث></مصطلح_صيغ>"#;
        let index = build([(5, a, true), (2, a, true), (9, b, false)]).unwrap();
        assert_eq!(ids(&index, "راوي", false, 3919), vec![2, 5]);
        assert_eq!(ids(&index, "مصطلح_صيغ", true, 110), vec![9]);
        assert_eq!(ids(&index, "مصطلح_صيغ", true, 54), vec![9]);
    }

    #[test]
    fn a_form_of_a_narrators_name_is_indexed_under_its_tag_in_hadith_nodes_only() {
        let a = r#"<راوي ربط="2638" اسم="الأعمش">الأعمش</راوي> عن <راوي ربط="2638" اسم="والأعمش">والأعمش</راوي>"#;
        let b = r#"<راوي ربط="2638">سليمان</راوي>"#;
        let index = build([(4, a, true), (3, a, true), (5, b, true), (6, a, false)]).unwrap();
        assert_eq!(ids(&index, "راوي", false, 2638), vec![3, 4, 5, 6]);
        assert_eq!(ids(&index, "راوي اسم=الأعمش", false, 2638), vec![3, 4]);
        assert_eq!(ids(&index, "راوي اسم=والأعمش", false, 2638), vec![3, 4]);
        assert_eq!(index.links.len(), 3);
        // an element without ربط gives no row, whatever its اسم
        let c = r#"<راوي اسم="الأعمش">الأعمش</راوي>"#;
        assert!(build([(1, c, true)]).unwrap().links.is_empty());
    }

    #[test]
    fn an_empty_list_gives_no_row_and_an_odd_form_fails() {
        let empty = r#"<غريب ربط=" ">كلمة</غريب>"#;
        assert!(build([(1, empty, true)]).unwrap().links.is_empty());
        let odd = r#"<غريب ربط="12a">كلمة</غريب>"#;
        assert!(matches!(
            build([(1, odd, true)]),
            Err(BuildError::LinkForm { .. })
        ));
    }

    #[test]
    fn tags_that_are_not_indexed_are_ignored() {
        let c = r#"<متن ربط="1000031">إنما الأعمال بالنيات</متن>"#;
        assert!(build([(1, c, true)]).unwrap().links.is_empty());
    }

    #[test]
    fn hadith_numbers_are_indexed_by_kind_and_word_for_hadith_nodes_only() {
        let c = r#"<رقم_حديث نوع="حرف">405 </رقم_حديث><رقم_حديث نوع="مطبوع">407 / 2</رقم_حديث>"#;
        let index = build([(7, c, true), (8, c, false)]).unwrap();
        let get = |k: i64, t: &str| {
            let blob = &index
                .numbers
                .iter()
                .find(|(key, _)| key.0 == k && key.1 == t)
                .unwrap()
                .1;
            packed::unpack_ids(blob).unwrap()
        };
        assert_eq!(get(1, "405"), vec![7]);
        assert_eq!(get(2, "407"), vec![7]);
        assert_eq!(get(2, "2"), vec![7]);
        assert!(build([(1, r#"<رقم_حديث نوع="؟">1</رقم_حديث>"#, true)]).is_err());
    }

    /// A database with the three tables the builder reads and the two it fills; `t()` is the identity.
    fn tiny_db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.create_scalar_function(
            "t",
            1,
            rusqlite::functions::FunctionFlags::SQLITE_UTF8,
            |ctx| ctx.get::<Option<String>>(0),
        )
        .unwrap();
        conn.execute_batch(
            "CREATE TABLE node (id INTEGER PRIMARY KEY, content TEXT);
             CREATE TABLE hadith (node_id INTEGER PRIMARY KEY);
             CREATE TABLE markup_link (tag TEXT, in_list INTEGER, link INTEGER, nodes BLOB, PRIMARY KEY (tag, in_list, link)) WITHOUT ROWID;
             CREATE TABLE hadith_number (kind INTEGER, token TEXT, nodes BLOB, PRIMARY KEY (kind, token)) WITHOUT ROWID;
             INSERT INTO hadith VALUES (1), (2);",
        )
        .unwrap();
        for (id, content) in [
            (
                1,
                r#"<رقم_حديث نوع="حرف">5</رقم_حديث><راوي ربط="7">أ</راوي>"#,
            ),
            (2, r#"<راوي ربط="7">ب</راوي>"#),
            (3, r#"<راوي ربط="7">ج</راوي>"#),
        ] {
            conn.execute(
                "INSERT INTO node VALUES (?1, ?2)",
                rusqlite::params![id, content],
            )
            .unwrap();
        }
        let index = build_from_db(&conn).unwrap();
        store(&conn, &index).unwrap();
        conn
    }

    #[test]
    fn a_stored_index_that_equals_the_rebuilt_one_passes() {
        let conn = tiny_db();
        assert_eq!(check(&conn).unwrap(), Vec::<String>::new());
        assert_eq!(nodes(&conn, "راوي", false, 7).unwrap(), vec![1, 2, 3]);
        assert_eq!(hadith_numbered(&conn, 1, "5").unwrap(), vec![1]);
    }

    #[test]
    fn the_verifier_detects_a_missing_node_an_extra_node_and_a_list_out_of_order() {
        let set = |conn: &Connection, ids: &[u8]| {
            conn.execute("UPDATE markup_link SET nodes = ?1", [ids])
                .unwrap();
        };
        let conn = tiny_db();
        set(&conn, &packed::pack_ids(&[1, 3]).unwrap());
        assert_eq!(
            check(&conn).unwrap().len(),
            1,
            "a node missing from the list"
        );
        let conn = tiny_db();
        set(&conn, &packed::pack_ids(&[1, 2, 3, 4]).unwrap());
        assert_eq!(check(&conn).unwrap().len(), 1, "an extra node in the list");
        let conn = tiny_db();
        // bytes that decode to a list that is not the ascending one (3, 4, 4)
        set(&conn, &[3, 3, 1, 0]);
        assert_eq!(
            check(&conn).unwrap().len(),
            1,
            "a list out of order or repeating"
        );
        let conn = tiny_db();
        conn.execute("DELETE FROM hadith_number", []).unwrap();
        assert_eq!(check(&conn).unwrap().len(), 1, "a missing row");
        conn.execute("INSERT INTO hadith_number VALUES (9, 'x', X'00')", [])
            .unwrap();
        assert_eq!(
            check(&conn).unwrap().len(),
            2,
            "plus a row that should not exist"
        );
    }

    /// Three books whose node ids run contiguous but not in book order (book 3: nodes 1-4, book 2: 5-8 without hadith
    /// nodes, book 1: 9-12); narrator 7 is named in nodes 2, 3, 6, 9, 10 and 12, narrator 8 in node 11 only.
    fn books_db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.create_scalar_function(
            "t",
            1,
            rusqlite::functions::FunctionFlags::SQLITE_UTF8,
            |ctx| ctx.get::<Option<String>>(0),
        )
        .unwrap();
        conn.execute_batch(
            "CREATE TABLE node (id INTEGER PRIMARY KEY, book_id INTEGER, content TEXT);
             CREATE INDEX ix_node_book_id ON node (book_id);
             CREATE TABLE hadith (node_id INTEGER PRIMARY KEY);
             CREATE TABLE book (id INTEGER PRIMARY KEY, title TEXT);
             CREATE TABLE markup_link (tag TEXT, in_list INTEGER, link INTEGER, nodes BLOB, PRIMARY KEY (tag, in_list, link)) WITHOUT ROWID;
             CREATE TABLE hadith_number (kind INTEGER, token TEXT, nodes BLOB, PRIMARY KEY (kind, token)) WITHOUT ROWID;
             INSERT INTO book VALUES (1, 'أ'), (2, 'ب'), (3, 'ج');
             INSERT INTO hadith VALUES (1), (2), (3), (4), (9), (10), (11), (12);",
        )
        .unwrap();
        for id in 1..=12 {
            let book = match id {
                1..=4 => 3,
                5..=8 => 2,
                _ => 1,
            };
            // narrator 9 in books 3 and 2 before his one hadith of book 1 (10)
            let content = match id {
                2 | 3 | 6 | 10 => r#"<راوي ربط="7">س</راوي><راوي ربط="9">ع</راوي>"#,
                9 | 12 => r#"<راوي ربط="7">س</راوي>"#,
                11 => r#"<راوي ربط="8">ص</راوي>"#,
                _ => "",
            };
            conn.execute(
                "INSERT INTO node VALUES (?1, ?2, ?3)",
                rusqlite::params![id, book, content],
            )
            .unwrap();
        }
        let index = build_from_db(&conn).unwrap();
        store(&conn, &index).unwrap();
        conn
    }

    #[test]
    fn a_narrators_hadiths_in_a_book_are_the_ones_counted_for_it() {
        let conn = books_db();
        let books = narrator_books(&conn, 7).unwrap();
        assert_eq!(
            books,
            vec![(1, Some("أ".to_owned()), 3), (3, Some("ج".to_owned()), 2)]
        );
        for (book, _, count) in &books {
            let hadiths = narrator_hadiths_in_book(&conn, 7, *book).unwrap();
            assert_eq!(i64::try_from(hadiths.len()).unwrap(), *count);
        }
        assert_eq!(
            narrator_hadiths_in_book(&conn, 7, 1).unwrap(),
            vec![9, 10, 12]
        );
        assert_eq!(narrator_hadiths_in_book(&conn, 7, 3).unwrap(), vec![2, 3]);
        // the hadith nodes naming him, all books together: node 6 is of book 2, which has no hadith nodes
        assert_eq!(
            narrator_text_hadiths(&conn, 7).unwrap(),
            vec![2, 3, 9, 10, 12]
        );
        assert!(narrator_text_hadiths(&conn, 99).unwrap().is_empty());
        assert_eq!(narrator_hadiths_in_book(&conn, 8, 1).unwrap(), vec![11]);
        // the nodes before the book are most of his list: the bisections still pass over them
        assert_eq!(narrator_hadiths_in_book(&conn, 9, 1).unwrap(), vec![10]);
    }

    /// A list that names a node the node table no longer has (an index left from another build of the table) still
    /// counts the nodes that are there: the missing node is passed over, first in the list or inside a book's run.
    /// Each count runs on its own thread and must end within a deadline: a walk that stalls on the missing node fails
    /// the test instead of hanging it.
    #[test]
    fn a_listed_node_without_a_node_row_is_passed_over() {
        let books = |deleted: &'static [i64]| {
            let (tx, rx) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                let conn = books_db();
                for id in deleted {
                    conn.execute("DELETE FROM node WHERE id = ?1", [id])
                        .unwrap();
                }
                // the stored list still names every node it was built from
                assert_eq!(
                    nodes(&conn, "راوي", false, 7).unwrap(),
                    vec![2, 3, 6, 9, 10, 12]
                );
                let _ = tx.send(narrator_books(&conn, 7).unwrap());
            });
            rx.recv_timeout(std::time::Duration::from_secs(10))
                .unwrap_or_else(|e| {
                    panic!("the count without nodes {deleted:?} gave no answer: {e}")
                })
        };
        let (a, c) = (Some("أ".to_owned()), Some("ج".to_owned()));
        // his first node gone: book 3 keeps node 3
        assert_eq!(books(&[2]), vec![(1, a.clone(), 3), (3, c.clone(), 1)]);
        // a node inside book 1's run gone: 9 and 12 are still counted
        assert_eq!(books(&[10]), vec![(1, a.clone(), 2), (3, c.clone(), 2)]);
        // the only node of book 2 in his list gone, between the runs of books 3 and 1
        assert_eq!(books(&[6]), vec![(1, a, 3), (3, c, 2)]);
        // every node of his list gone: no book
        assert!(books(&[2, 3, 6, 9, 10, 12]).is_empty());
    }

    #[test]
    fn a_book_without_his_hadiths_gives_none() {
        let conn = books_db();
        // named in book 2 outside hadith nodes, not named in book 3, no such book, no such narrator
        assert!(narrator_hadiths_in_book(&conn, 7, 2).unwrap().is_empty());
        assert!(narrator_hadiths_in_book(&conn, 8, 3).unwrap().is_empty());
        assert!(narrator_hadiths_in_book(&conn, 7, 99).unwrap().is_empty());
        assert!(narrator_hadiths_in_book(&conn, 99, 1).unwrap().is_empty());
    }

    #[test]
    fn the_three_kinds_of_hadith_number_are_known_by_name() {
        assert_eq!(
            ["حرف", "مطبوع", "طبعة_ثانية", "راوي"].map(number_kind),
            [Some(1), Some(2), Some(3), None]
        );
    }

    #[test]
    fn first_false_bisects_a_predicate_true_then_false() {
        for len in 0..70 {
            for cut in 0..=len {
                let mut asked = 0;
                let found = first_false(len, |i| {
                    assert!(i < len, "asked {i} of {len}");
                    asked += 1;
                    Ok(i < cut)
                });
                assert_eq!(found.unwrap(), cut);
                // a bisection: at most 7 looks for 70
                assert!(asked <= 7, "{asked} looks for {len}");
            }
        }
    }

    #[test]
    fn a_cell_without_markup_is_skipped_and_a_broken_one_fails() {
        assert_eq!(build([(1, "no markup", true)]).unwrap(), Index::default());
        assert!(matches!(
            build([(1, "<a>", true)]),
            Err(BuildError::Markup { .. })
        ));
    }
}
