//! The text tree of the books (كتب المتون): one node, its children, its ancestors, its pages.
//!
//! The reading order of a tree is the order of the node ids; `sibling_ord` only rebuilds the nested-set
//! numbering and is not used here.

use rusqlite::{Connection, OptionalExtension};

use crate::not_names;
use crate::search::book::plain;
use crate::search::lexical::{normalise_query, text_words, without_signs};

/// A node of a book: a heading or a paragraph (hadith text or service text).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct Node {
    pub id: i64,
    pub book_id: i64,
    pub book_title: Option<String>,
    pub parent_id: Option<i64>,
    pub is_leaf: Option<bool>,
    pub is_paragraph: Option<bool>,
    pub content: Option<String>,
    pub tarf: Option<String>,
    pub part_num: Option<i64>,
    pub page_num: Option<i64>,
    pub services_mask: Option<i64>,
    /// The hadith-only fields, for a node of a hadith book.
    pub hadith: Option<HadithFields>,
    /// Position of the node among the nodes of its book (1-based, by id).
    pub ordinal_in_book: i64,
    /// The book's last volume, its highest `part_num`: 1 (or less) in a book without volumes, whose places are told by
    /// their page alone.
    pub last_part: Option<i64>,
    /// The next / previous paragraph of the book in id order (0 for a heading; at the ends of a book the value kept for the book).
    pub next_paragraph: Option<i64>,
    pub prev_paragraph: Option<i64>,
    /// The node itself for a paragraph; for a heading the first paragraph after it in the book.
    pub paragraph_id: Option<i64>,
    /// The heading texts shown above a paragraph (the title of its section and of its chapter).
    pub section_text: Option<String>,
    pub chapter_text: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct HadithFields {
    pub numbering_original: Option<String>,
    pub numbering_print1: Option<String>,
    pub numbering_print2: Option<String>,
    pub compiler_id: Option<i64>,
    /// The books that report the hadith, in the order of the list.
    pub takhreej_books: Vec<i64>,
}

/// A child or an ancestor in a list of headings.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct Heading {
    pub id: i64,
    pub is_leaf: Option<bool>,
    pub tarf: Option<String>,
}

/// Whether the node belongs to a hadith book.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub(crate) fn is_hadith_node(conn: &Connection, id: i64) -> rusqlite::Result<bool> {
    conn.prepare_cached("SELECT EXISTS(SELECT 1 FROM hadith WHERE node_id = ?1)")?
        .query_row([id], |r| r.get(0))
}

/// The children of a node inside one book as headings, in reading order (`parent_id` 0 for the roots of the book).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn headings_in_book(
    conn: &Connection,
    parent_id: i64,
    book_id: i64,
) -> rusqlite::Result<Vec<Heading>> {
    let mut stmt = conn.prepare(
        "SELECT id, is_leaf, t(tarf) FROM node WHERE parent_id = ?1 AND book_id = ?2 ORDER BY id",
    )?;
    stmt.query_map([parent_id, book_id], |r| {
        Ok(Heading {
            id: r.get(0)?,
            is_leaf: r.get(1)?,
            tarf: r.get(2)?,
        })
    })?
    .collect()
}

/// The children of a node inside one book, as (node id, first paragraph at or after the node).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn children_in_book(
    conn: &Connection,
    parent_id: i64,
    book_id: i64,
) -> rusqlite::Result<Vec<(i64, Option<i64>)>> {
    let ids: Vec<i64> = conn
        .prepare("SELECT id FROM node WHERE parent_id = ?1 AND book_id = ?2 ORDER BY id")?
        .query_map([parent_id, book_id], |r| r.get(0))?
        .collect::<Result<_, _>>()?;
    ids.into_iter()
        .map(|id| Ok((id, paragraph(conn, Walk::AtOrAfter, id, book_id)?)))
        .collect()
}

/// The node and its ancestors up to the root of its tree, from the root down.
///
/// The walk stops at a parent outside the table, at a parent of the other kind (a hadith node under a heading of a
/// service book), and at a node already met: the data has no cycle (no node has `parent_id >= id`), but a damaged
/// file must not loop.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn ancestors(conn: &Connection, id: i64) -> rusqlite::Result<Vec<Heading>> {
    let mut up =
        conn.prepare_cached("SELECT is_leaf, t(tarf), parent_id FROM node WHERE id = ?1")?;
    let mut chain = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let hadith = is_hadith_node(conn, id)?;
    let mut cur = Some(id);
    while let Some(i) = cur {
        if !seen.insert(i) {
            break;
        }
        let row: Option<(Option<bool>, Option<String>, Option<i64>)> = up
            .query_row([i], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .optional()?;
        let Some((leaf, tarf, parent)) = row else {
            break;
        };
        if i != id && is_hadith_node(conn, i)? != hadith {
            break;
        }
        chain.push(Heading {
            id: i,
            is_leaf: leaf,
            tarf,
        });
        cur = parent;
    }
    chain.reverse();
    Ok(chain)
}

/// Which way [`paragraph`] walks from a node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Walk {
    AtOrAfter,
    Forward,
    Back,
}

/// The first paragraph of the book in id order after `id` (`Forward`, or at `id` itself with `AtOrAfter`), or the
/// last one before it (`Back`).
///
/// The walk follows the rowid and stops at the first paragraph or at the first node of another book: the node ids of
/// a book are contiguous (asserted on the full data by `markup_index_real`), so a node of another book is the end of
/// this one. Without that stop, the first and the last paragraph of a book walked the rest of the 940,182-row table
/// (115-210 ms).
fn paragraph(
    conn: &Connection,
    walk: Walk,
    id: i64,
    book_id: i64,
) -> rusqlite::Result<Option<i64>> {
    let sql = match walk {
        Walk::AtOrAfter => {
            "SELECT id, book_id FROM node WHERE id >= ?1 AND (+is_paragraph = 1 OR +book_id <> ?2) ORDER BY id LIMIT 1"
        }
        Walk::Forward => {
            "SELECT id, book_id FROM node WHERE id > ?1 AND (+is_paragraph = 1 OR +book_id <> ?2) ORDER BY id LIMIT 1"
        }
        Walk::Back => {
            "SELECT id, book_id FROM node WHERE id < ?1 AND (+is_paragraph = 1 OR +book_id <> ?2) ORDER BY id DESC LIMIT 1"
        }
    };
    let found: Option<(i64, i64)> = conn
        .prepare_cached(sql)?
        .query_row([id, book_id], |r| Ok((r.get(0)?, r.get(1)?)))
        .optional()?;
    Ok(found.and_then(|(id, book)| (book == book_id).then_some(id)))
}

/// One node with everything a screen shows: the book, the hadith fields, the neighbouring paragraphs and the headings above.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn node(conn: &Connection, id: i64) -> rusqlite::Result<Option<Node>> {
    let head = conn
        .prepare_cached(
            "SELECT n.book_id, b.title, n.parent_id, n.is_leaf, n.is_paragraph, t(n.content), t(n.tarf), n.part_num,
                    n.page_num, n.services_mask, b.first_paragraph_prev_id, b.last_paragraph_next_id
             FROM node n JOIN book b ON b.id = n.book_id WHERE n.id = ?1",
        )?
        .query_row([id], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, Option<String>>(1)?,
                    r.get::<_, Option<i64>>(2)?,
                    r.get::<_, Option<bool>>(3)?,
                    r.get::<_, Option<bool>>(4)?,
                    r.get::<_, Option<String>>(5)?
                        .map(|c| not_names::clear(id, c)),
                    r.get::<_, Option<String>>(6)?,
                    r.get::<_, Option<i64>>(7)?,
                    r.get::<_, Option<i64>>(8)?,
                    r.get::<_, Option<i64>>(9)?,
                    r.get::<_, Option<i64>>(10)?,
                    r.get::<_, Option<i64>>(11)?,
                ))
            })
        .optional()?;
    let Some((
        book_id,
        book_title,
        parent_id,
        is_leaf,
        is_paragraph,
        content,
        tarf,
        part_num,
        page_num,
        services_mask,
        first_prev,
        last_next,
    )) = head
    else {
        return Ok(None);
    };
    let hadith = conn
        .prepare_cached(
            "SELECT numbering_original, numbering_print1, numbering_print2, compiler_id FROM hadith WHERE node_id = ?1",
        )?
        .query_row([id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
        .optional()?;
    let hadith = match hadith {
        None => None,
        Some((numbering_original, numbering_print1, numbering_print2, compiler_id)) => {
            Some(HadithFields {
                numbering_original,
                numbering_print1,
                numbering_print2,
                compiler_id,
                takhreej_books: conn
                    .prepare_cached(
                        "SELECT book_id FROM hadith_takhreej_book WHERE node_id = ?1 ORDER BY pos",
                    )?
                    .query_map([id], |r| r.get(0))?
                    .collect::<Result<_, _>>()?,
            })
        }
    };
    // the node's number in its book: its id - the smallest id of the book + 1. min(id) reads the book's whole range of
    // ix_node_book_id_parent_id (book_id, then parent_id: the ids are not in order inside it), about 4 ms for the
    // largest book (57, 63,313 nodes)
    let ordinal_in_book: i64 = conn
        .prepare_cached("SELECT ?1 - min(id) + 1 FROM node WHERE book_id = ?2")?
        .query_row([id, book_id], |r| r.get(0))?;
    let last_part = conn
        .prepare_cached("SELECT max(part_num) FROM node WHERE book_id = ?1")?
        .query_row([book_id], |r| r.get(0))?;
    let para = is_paragraph.unwrap_or(false);
    let (next, prev) = if para {
        (
            paragraph(conn, Walk::Forward, id, book_id)?.or(last_next),
            paragraph(conn, Walk::Back, id, book_id)?.or(first_prev),
        )
    } else {
        (Some(0), Some(0))
    };
    let paragraph_id = if para {
        Some(id)
    } else {
        paragraph(conn, Walk::AtOrAfter, id, book_id)?
    };
    let (section_text, chapter_text) = if para {
        headings_over(conn, id, parent_id)?
    } else {
        (Some(" ".to_owned()), Some(" ".to_owned()))
    };
    Ok(Some(Node {
        id,
        book_id,
        book_title,
        parent_id,
        is_leaf,
        is_paragraph,
        content,
        tarf,
        part_num,
        page_num,
        services_mask,
        hadith,
        ordinal_in_book,
        last_part,
        next_paragraph: next,
        prev_paragraph: prev,
        paragraph_id,
        section_text,
        chapter_text,
    }))
}

/// The texts of the headings a paragraph is under, its section's (كتاب) and its chapter's (باب):
/// a blank where it is under none.
fn headings_over(
    conn: &Connection,
    id: i64,
    parent_id: Option<i64>,
) -> rusqlite::Result<(Option<String>, Option<String>)> {
    let chain = ancestors(conn, id)?;
    let depth = chain.len();
    let mut section = if depth >= 2 {
        Some(format!(" {}", chain[1].tarf.clone().unwrap_or_default()))
    } else {
        None
    };
    let mut chapter = if depth >= 4 {
        parent_id
            .and_then(|p| chain.iter().find(|h| h.id == p))
            .and_then(|h| h.tarf.clone())
    } else {
        Some(" ".to_owned())
    };
    if let Some((s, c)) = conn
        .prepare_cached(
            "SELECT section_text, chapter_text FROM node_heading_override WHERE node_id = ?1",
        )?
        .query_row([id], |r| {
            Ok((
                r.get::<_, Option<String>>(0)?,
                r.get::<_, Option<String>>(1)?,
            ))
        })
        .optional()?
    {
        section = s.or(section);
        chapter = c.or(chapter);
    }
    Ok((section, chapter))
}

/// The section (كتاب) and the chapter (باب) a text is in, none where it is in none.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct NodeChapter {
    pub id: i64,
    pub section: Option<String>,
    pub chapter: Option<String>,
}

/// The section and the chapter of some texts, in the order asked (an unknown id is left out): what
/// «التخريج» gives beside each narration.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn chapters_by_ids(conn: &Connection, ids: &[i64]) -> rusqlite::Result<Vec<NodeChapter>> {
    let mut parent = conn.prepare_cached("SELECT parent_id FROM node WHERE id = ?1")?;
    let some = |s: Option<String>| s.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty());
    let mut out = Vec::with_capacity(ids.len());
    for &id in ids {
        let Some(up) = parent.query_row([id], |r| r.get(0)).optional()? else {
            continue;
        };
        let (section, chapter) = headings_over(conn, id, up)?;
        out.push(NodeChapter {
            id,
            section: some(section),
            chapter: some(chapter),
        });
    }
    Ok(out)
}

/// A text as a list shows it: its book, its opening words, its hadith number and its place. One query a node, where [`node`]
/// reads the whole record (ten queries and the full text): 300 hadith of a takhreej in a few milliseconds instead of
/// 200, and a few kilobytes instead of a megabyte.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct NodeCard {
    pub id: i64,
    pub book_id: i64,
    pub book_title: Option<String>,
    pub tarf: Option<String>,
    /// The hadith's printed number (`numbering_print1`), for a node of a hadith book.
    pub number: Option<String>,
    /// The part and page of the edition the text begins on.
    pub part: Option<i64>,
    pub page: Option<i64>,
}

/// A card with the whole text, for the lists that cut an excerpt of it (search results, the texts of a subject) or
/// show it (a narrator's biographies).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct NodeText {
    #[serde(flatten)]
    pub card: NodeCard,
    pub content: Option<String>,
}

/// What tells a text without our id, which may change when the books are replaced by corrected ones: kept with what the
/// user writes on it (userdb.rs).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
pub struct TextRef {
    pub book_id: i64,
    pub book_title: Option<String>,
    /// The hadith's printed number, as the window shows it (`numbering_print1`); none for a text without one.
    pub number: Option<String>,
    /// The first [`TextRef::LETTERS`] characters of the hadith's words, after the title of its chapter and its numbers (of
    /// the text's, where it has no number): no markup, vowel signs or punctuation, one space between them.
    pub start: String,
}

impl TextRef {
    pub const LETTERS: usize = 100;

    fn of(t: NodeText) -> Self {
        let some = |s: Option<String>| s.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty());
        // a heading may have its words in the title alone
        let text = some(t.content).or(some(t.card.tarf)).unwrap_or_default();
        let mut words = Self::words(after_numbers(&text));
        if words.is_empty() {
            words = Self::words(&text);
        }
        let start: String = words.chars().take(Self::LETTERS).collect();
        Self {
            book_id: t.card.book_id,
            book_title: t.card.book_title,
            number: some(t.card.number),
            start: start.trim_end().to_owned(),
        }
    }

    fn words(text: &str) -> String {
        let text = normalise_query(&plain(text));
        let text = without_signs(&text).unwrap_or(text);
        text_words(&text).collect::<Vec<_>>().join(" ")
    }
}

/// The text after the first numbers of a hadith in it (one for each edition, side by side): a chapter's first hadith has
/// the chapter's title before them. The whole text where there is no number.
fn after_numbers(text: &str) -> &str {
    const NUMBER: &str = "<رقم_حديث";
    let Some(at) = text.find(NUMBER) else {
        return text;
    };
    let mut rest = &text[at..];
    while rest.trim_start().starts_with(NUMBER) {
        let Some((_, after)) = rest
            .split_once("</رقم_حديث")
            .and_then(|(_, tail)| tail.split_once('>'))
        else {
            break;
        };
        rest = after;
    }
    rest
}

/// What tells each of the given texts, with its id; unknown ids are left out.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn text_refs(conn: &Connection, ids: &[i64]) -> rusqlite::Result<Vec<(i64, TextRef)>> {
    Ok(read_cards(conn, ids, true)?
        .into_iter()
        .map(|t| (t.card.id, TextRef::of(t)))
        .collect())
}

/// The cards of the given nodes, by book and then id; unknown ids are left out.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn cards_by_ids(conn: &Connection, ids: &[i64]) -> rusqlite::Result<Vec<NodeCard>> {
    Ok(read_cards(conn, ids, false)?
        .into_iter()
        .map(|t| t.card)
        .collect())
}

/// The cards of the given nodes with their text, by book and then id; unknown ids are left out.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn texts_by_ids(conn: &Connection, ids: &[i64]) -> rusqlite::Result<Vec<NodeText>> {
    read_cards(conn, ids, true)
}

fn read_cards(conn: &Connection, ids: &[i64], content: bool) -> rusqlite::Result<Vec<NodeText>> {
    let mut stmt = conn.prepare_cached(if content {
        "SELECT n.id, n.book_id, b.title, t(n.tarf), h.numbering_print1, n.part_num, n.page_num, t(n.content)
         FROM node n JOIN book b ON b.id = n.book_id LEFT JOIN hadith h ON h.node_id = n.id WHERE n.id = ?1"
    } else {
        "SELECT n.id, n.book_id, b.title, t(n.tarf), h.numbering_print1, n.part_num, n.page_num, NULL
         FROM node n JOIN book b ON b.id = n.book_id LEFT JOIN hadith h ON h.node_id = n.id WHERE n.id = ?1"
    })?;
    let mut out = Vec::with_capacity(ids.len());
    for &id in ids {
        let text = stmt
            .query_row([id], |r| {
                Ok(NodeText {
                    card: NodeCard {
                        id: r.get(0)?,
                        book_id: r.get(1)?,
                        book_title: r.get(2)?,
                        tarf: r.get(3)?,
                        number: r.get(4)?,
                        part: r.get(5)?,
                        page: r.get(6)?,
                    },
                    content: r
                        .get::<_, Option<String>>(7)?
                        .map(|c| not_names::clear(id, c)),
                })
            })
            .optional()?;
        out.extend(text);
    }
    out.sort_by_key(|t| (t.card.book_id, t.card.id));
    Ok(out)
}

/// The texts of a book that stand on a printed page (the first 20, ascending): `part` 0 matches any part.
///
/// The book's nodes are one range of ids (contiguous, asserted by `markup_index_real`), so `node_page` is read over
/// that range through its `node_id` index: 15 ms became 7 for the largest book, where the join read every node of
/// the book and probed `node_page` for each.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn nodes_on_page(
    conn: &Connection,
    book: i64,
    part: i64,
    page: i64,
) -> rusqlite::Result<Vec<i64>> {
    conn.prepare_cached(
        "SELECT DISTINCT node_id FROM node_page
         WHERE node_id BETWEEN (SELECT min(id) FROM node WHERE book_id = ?1) AND (SELECT max(id) FROM node WHERE book_id = ?1)
           AND page_num = ?3 AND (?2 = 0 OR part_num = ?2)
         ORDER BY node_id LIMIT 20",
    )?
    .query_map([book, part, page], |r| r.get(0))?
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_is_told_by_its_first_words_after_the_chapter_and_the_numbers() {
        let start = |content: &str| {
            TextRef::of(NodeText {
                card: NodeCard {
                    id: 1,
                    book_id: 1,
                    book_title: None,
                    tarf: Some("بَابٌ".into()),
                    number: Some("10 ".into()),
                    part: None,
                    page: None,
                },
                content: Some(content.into()),
            })
            .start
        };
        let numbers =
            r#"<رقم_حديث نوع="طبعة_ثانية">10 </رقم_حديث><رقم_حديث نوع="مطبوع">11 </رقم_حديث>"#;
        let hadith = "- <راوي ربط=\"3\">آدَمُ بْنُ إِيَاسٍ </راوي>، قَالَ: «نَعَمْ»";
        assert_eq!(
            start(&format!("<مسألة>بَابُ الْقَبَاءِ <نه/>{numbers}{hadith}")),
            "آدم بن إياس قال نعم"
        );
        assert_eq!(start(hadith), "آدم بن إياس قال نعم");
        // no words after the numbers, no text: what there is
        assert_eq!(start(&format!("بَابٌ {numbers}")), "باب 10 11");
        assert_eq!(start(" "), "باب");
        assert_eq!(start(&"حدثنا ".repeat(50)).chars().count(), 100);
    }
    use rusqlite::functions::FunctionFlags;

    /// Book 1 is nodes 1-5, book 2 nodes 6-9 (each book one range of ids, as in the data):
    /// 1 heading (root), 2 paragraph, 3 heading, 4 paragraph, 5 heading with no paragraph after it in its book;
    /// 6 heading (root), 7 paragraph (a hadith), 8 heading, 9 paragraph. Book 1 keeps 900 before its first paragraph
    /// and 901 after its last, book 2 keeps 902 and 903.
    fn db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        crate::schema::Schema::load().create(&conn).unwrap();
        // the texts here are plain: t() reads them as they are
        conn.create_scalar_function("t", 1, FunctionFlags::SQLITE_DETERMINISTIC, |ctx| {
            ctx.get::<Option<String>>(0)
        })
        .unwrap();
        conn.execute_batch(
            "INSERT INTO author (id, name) VALUES (1, 'a');
             INSERT INTO book (id, title, author_id, first_paragraph_prev_id, last_paragraph_next_id) VALUES
               (1, 'الأول', 1, 900, 901), (2, 'الثاني', 1, 902, 903);
             INSERT INTO node (id, book_id, parent_id, sibling_ord, is_leaf, is_paragraph, content, tarf) VALUES
               (1, 1, 0, 1, 0, 0, NULL, 'باب'), (2, 1, 1, 1, 1, 1, 'نص ٢', 'أ'), (3, 1, 1, 2, 0, 0, NULL, 'فصل'),
               (4, 1, 3, 1, 1, 1, 'نص ٤', 'ب'), (5, 1, 0, 2, 1, 0, NULL, 'خاتمة'),
               (6, 2, 0, 1, 0, 0, NULL, 'كتاب'), (7, 2, 6, 1, 1, 1, 'نص ٧', 'ج'), (8, 2, 6, 2, 0, 0, NULL, 'باب'),
               (9, 2, 8, 1, 1, 1, 'نص ٩', 'د');
             INSERT INTO hadith (node_id, numbering_print1) VALUES (7, '12');
             INSERT INTO node_page (node_id, page_seq, part_num, page_num) VALUES
               (2, 1, 1, 10), (4, 2, 1, 11), (4, 3, 2, 10), (7, 1, 1, 10), (9, 2, 1, 10);",
        )
        .unwrap();
        conn
    }

    fn neighbours(conn: &Connection, id: i64) -> (Option<i64>, Option<i64>, Option<i64>) {
        let n = node(conn, id).unwrap().unwrap();
        (n.prev_paragraph, n.next_paragraph, n.paragraph_id)
    }

    #[test]
    fn the_neighbours_of_a_paragraph_stay_in_its_book() {
        let conn = db();
        // the first and the last paragraph of a book take the book's kept values, never the other book's paragraphs
        assert_eq!(neighbours(&conn, 2), (Some(900), Some(4), Some(2)));
        assert_eq!(neighbours(&conn, 4), (Some(2), Some(901), Some(4)));
        assert_eq!(neighbours(&conn, 7), (Some(902), Some(9), Some(7)));
        assert_eq!(neighbours(&conn, 9), (Some(7), Some(903), Some(9)));
    }

    #[test]
    fn a_heading_points_to_the_first_paragraph_after_it_in_its_book() {
        let conn = db();
        assert_eq!(neighbours(&conn, 1), (Some(0), Some(0), Some(2)));
        assert_eq!(neighbours(&conn, 3), (Some(0), Some(0), Some(4)));
        // nothing after it in book 1: not paragraph 7 of book 2
        assert_eq!(neighbours(&conn, 5), (Some(0), Some(0), None));
        assert_eq!(
            children_in_book(&conn, 0, 1).unwrap(),
            vec![(1, Some(2)), (5, None)]
        );
    }

    #[test]
    fn the_ordinal_counts_from_the_first_node_of_the_book() {
        let conn = db();
        assert_eq!(node(&conn, 4).unwrap().unwrap().ordinal_in_book, 4);
        assert_eq!(node(&conn, 7).unwrap().unwrap().ordinal_in_book, 2);
        assert_eq!(node(&conn, 99).unwrap(), None);
    }

    #[test]
    fn a_text_says_the_last_volume_of_its_book() {
        let conn = db();
        conn.execute_batch(
            "UPDATE node SET part_num = 1, page_num = id WHERE book_id = 2;
             UPDATE node SET part_num = id, page_num = 3 WHERE id IN (2, 4);",
        )
        .unwrap();
        let last = |id| node(&conn, id).unwrap().unwrap().last_part;
        assert_eq!((last(2), last(4), last(7)), (Some(4), Some(4), Some(1)));
        conn.execute("UPDATE node SET part_num = NULL", []).unwrap();
        assert_eq!(last(2), None);
    }

    #[test]
    fn the_ancestors_run_from_the_root_down() {
        let conn = db();
        let ids = |id| -> Vec<i64> { ancestors(&conn, id).unwrap().iter().map(|h| h.id).collect() };
        assert_eq!(ids(4), vec![1, 3, 4]);
        assert_eq!(ids(2), vec![1, 2]);
        // a hadith node's walk stops at a heading that is not a hadith node
        assert_eq!(ids(7), vec![7]);
        assert_eq!(ids(99), Vec::<i64>::new());
        let n = node(&conn, 4).unwrap().unwrap();
        assert_eq!(n.section_text.as_deref(), Some(" فصل"));
    }

    #[test]
    fn the_chapters_of_some_texts_are_those_of_each_ones_record() {
        let conn = db();
        // 11 is three headings deep, each a hadith node, as the headings of the books of hadith are: book, section, chapter
        conn.execute_batch(
            "INSERT INTO node (id, book_id, parent_id, sibling_ord, is_leaf, is_paragraph, content, tarf) VALUES
               (10, 1, 3, 2, 0, 0, NULL, ' باب النية '), (11, 1, 10, 1, 1, 1, 'نص ١١', 'ه');
             INSERT INTO node_heading_override (node_id, section_text, chapter_text) VALUES (9, 'كتاب آخر', NULL);",
        )
        .unwrap();
        let got = chapters_by_ids(&conn, &[11, 99, 4, 9, 7]).unwrap();
        let got: Vec<(i64, Option<&str>, Option<&str>)> = got
            .iter()
            .map(|c| (c.id, c.section.as_deref(), c.chapter.as_deref()))
            .collect();
        // in the order asked, 99 left out; the blanks the record keeps are none here, and what is stored for a text
        // is before what its headings say
        assert_eq!(
            got,
            vec![
                (11, Some("فصل"), Some("باب النية")),
                (4, Some("فصل"), None),
                (9, Some("كتاب آخر"), None),
                (7, None, None),
            ]
        );
        for (id, section, chapter) in got {
            let n = node(&conn, id).unwrap().unwrap();
            let shown = |s: &Option<String>| s.as_deref().unwrap_or_default().trim().to_owned();
            assert_eq!(shown(&n.section_text), section.unwrap_or_default());
            assert_eq!(shown(&n.chapter_text), chapter.unwrap_or_default());
        }
    }

    #[test]
    fn a_cycle_of_parents_ends_the_ancestor_walk() {
        let conn = db();
        conn.execute_batch("UPDATE node SET parent_id = 3 WHERE id = 1")
            .unwrap();
        let ids: Vec<i64> = ancestors(&conn, 4).unwrap().iter().map(|h| h.id).collect();
        assert_eq!(ids, vec![1, 3, 4]);
        conn.execute_batch("UPDATE node SET parent_id = 2 WHERE id = 2")
            .unwrap();
        // a node that is its own parent
        let ids: Vec<i64> = ancestors(&conn, 2).unwrap().iter().map(|h| h.id).collect();
        assert_eq!(ids, vec![2]);
    }

    #[test]
    fn texts_are_cards_with_their_content_by_book_then_id() {
        let conn = db();
        let texts = texts_by_ids(&conn, &[9, 99, 7, 2]).unwrap();
        let got: Vec<(i64, Option<&str>, Option<&str>)> = texts
            .iter()
            .map(|t| (t.card.id, t.card.number.as_deref(), t.content.as_deref()))
            .collect();
        assert_eq!(
            got,
            vec![
                (2, None, Some("نص ٢")),
                (7, Some("12"), Some("نص ٧")),
                (9, None, Some("نص ٩"))
            ]
        );
        let cards: Vec<NodeCard> = texts.into_iter().map(|t| t.card).collect();
        assert_eq!(cards, cards_by_ids(&conn, &[9, 99, 7, 2]).unwrap());
    }

    #[test]
    fn the_nodes_on_a_page_are_those_of_the_book() {
        let conn = db();
        assert_eq!(nodes_on_page(&conn, 1, 0, 10).unwrap(), vec![2, 4]);
        assert_eq!(nodes_on_page(&conn, 1, 1, 10).unwrap(), vec![2]);
        assert_eq!(nodes_on_page(&conn, 1, 2, 10).unwrap(), vec![4]);
        assert_eq!(nodes_on_page(&conn, 2, 0, 10).unwrap(), vec![7, 9]);
        assert_eq!(nodes_on_page(&conn, 3, 0, 10).unwrap(), Vec::<i64>::new());
    }
}
