//! Takhreej (تخريج), agreed and additions between the books (متفق وزوائد المصنفات), the witnesses (شواهد), the compound
//! matns, and the passages of the takhreej and ilal books on a hadith.

use std::collections::HashMap;

use rusqlite::{Connection, OptionalExtension};

use crate::criticism::{SayRef, add_ref};
use crate::soundness::Matn;

/// The `hadith_service` type of the takhreej and ilal books' passages on a hadith («تخريج كتب التخريج والعلل»).
pub const TAKHREEJ_BOOKS_TYPE: i64 = 8;

/// Where the takhreej and ilal books (العلل لابن أبي حاتم والدارقطني، تحفة الأشراف، نصب الراية، البدر المنير، مجمع
/// الزوائد، التلخيص الحبير، إتحاف المهرة) speak of a hadith: its book, part and page, opening the node, by the
/// death year of the book's author
/// (`book.takhreej_author_death_year`), then the node, each node once (15,955 nodes the data ties to a hadith twice or
/// more), with the passage the data names (`hadith_service.reserve`, a `<متن>` or a saying of the node) to mark, or several when
/// the rows of a node name different ones (2,772), or none (389,368 rows give 0).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn takhreej_books(conn: &Connection, hadith_id: i64) -> rusqlite::Result<Vec<SayRef>> {
    let mut out = Vec::new();
    let mut stmt = conn.prepare_cached(
        "SELECT s.service_node_id, n.book_id, b.title, n.part_num, n.page_num, h.numbering_print1, s.reserve
         FROM hadith_service s JOIN node n ON n.id = s.service_node_id LEFT JOIN book b ON b.id = n.book_id
         LEFT JOIN hadith h ON h.node_id = n.id
         WHERE s.hadith_id = ?1 AND s.type_id = ?2
         ORDER BY b.takhreej_author_death_year, s.service_node_id, s.seq",
    )?;
    for r in stmt.query_map([hadith_id, TAKHREEJ_BOOKS_TYPE], |r| SayRef::read(r, 0))? {
        add_ref(&mut out, r?);
    }
    Ok(out)
}

/// The groups a hadith belongs to in the takhreej table, one entry per row (a group can repeat).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn groups_of(conn: &Connection, hadith_id: i64) -> rusqlite::Result<Vec<i64>> {
    conn.prepare("SELECT group_id FROM takhreej WHERE hadith_id = ?1 ORDER BY seq")?
        .query_map([hadith_id], |r| r.get(0))?
        .collect()
}

/// The hadiths of a takhreej group, one entry per row.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn hadiths_in_group(conn: &Connection, group_id: i64) -> rusqlite::Result<Vec<i64>> {
    conn.prepare("SELECT hadith_id FROM takhreej WHERE group_id = ?1 ORDER BY hadith_id, seq")?
        .query_map([group_id], |r| r.get(0))?
        .collect()
}

/// The different hadiths that share a takhreej group with the hadith (the hadith itself included).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn hadiths_sharing_a_group(conn: &Connection, hadith_id: i64) -> rusqlite::Result<Vec<i64>> {
    conn.prepare(
        "SELECT DISTINCT t2.hadith_id FROM takhreej t1 JOIN takhreej t2 ON t2.group_id = t1.group_id
         WHERE t1.hadith_id = ?1 ORDER BY t2.hadith_id",
    )?
    .query_map([hadith_id], |r| r.get(0))?
    .collect()
}

/// A narration of a hadith's takhreej, with all that a takhreej cites it by: «البخاري في «صحيحه» (١/٦) برقم (١)».
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct Narration {
    pub id: i64,
    pub book_id: i64,
    /// The book's title («صحيح البخاري»).
    pub title: String,
    /// The author's name as a takhreej gives it («البخاري»), and his death year.
    pub author: Option<String>,
    pub author_death_year: Option<i64>,
    /// The book after its author's name («صحيحه», «السنن الكبرى»).
    pub cited_as: Option<String>,
    /// The printed number (`numbering_print1`); null when the edition gives it none.
    pub number: Option<String>,
    pub part: Option<i64>,
    pub page: Option<i64>,
    /// The takhreej groups it shares with the hadith; none for a hadith the data puts in no group.
    pub groups: Vec<i64>,
    /// Whether its matn has the words of the hadith's, or most of them in their order ([`Matn::is_near`]): a group
    /// joins texts of one Companion on one matter, and «رواه أبو داود» is not to be said of words he does not have.
    /// False also for a text whose matn the data does not tag («مثله»); null when the hadith's own is not tagged, and
    /// nothing is compared.
    pub same_words: Option<bool>,
}

/// The takhreej of a hadith whole: it and every hadith that shares a takhreej group with it, by the books' order in the
/// app's lists (`book.sort_order`: the six books first), then as the book has them. A hadith in no group is alone in its
/// own; an unknown id has none.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn narrations(conn: &Connection, hadith_id: i64) -> rusqlite::Result<Vec<Narration>> {
    let columns = "n.id, n.book_id, b.title, b.takhreej_author, b.takhreej_author_death_year, b.takhreej_book,
                nullif(trim(h.numbering_print1), ''), n.part_num, n.page_num";
    let joined = "JOIN book b ON b.id = n.book_id JOIN hadith h ON h.node_id = n.id";
    let read = |r: &rusqlite::Row<'_>| -> rusqlite::Result<Narration> {
        Ok(Narration {
            id: r.get(0)?,
            book_id: r.get(1)?,
            title: r.get(2)?,
            author: r.get(3)?,
            author_death_year: r.get(4)?,
            cited_as: r.get(5)?,
            number: r.get(6)?,
            part: r.get(7)?,
            page: r.get(8)?,
            groups: Vec::new(),
            same_words: None,
        })
    };
    // CROSS JOIN keeps the order: from the hadith's groups to their hadiths
    let mut stmt = conn.prepare_cached(&format!(
        "SELECT {columns}, t2.group_id
         FROM takhreej t1 CROSS JOIN takhreej t2 ON t2.group_id = t1.group_id CROSS JOIN node n ON n.id = t2.hadith_id
         {joined} WHERE t1.hadith_id = ?1 ORDER BY b.sort_order, b.id, n.id, t2.group_id"
    ))?;
    let mut out: Vec<Narration> = Vec::new();
    let mut rows = stmt.query([hadith_id])?;
    while let Some(r) = rows.next()? {
        let id: i64 = r.get(0)?;
        if out.last().is_none_or(|n| n.id != id) {
            out.push(read(r)?);
        }
        let group: i64 = r.get(9)?;
        if let Some(n) = out.last_mut()
            && n.groups.last() != Some(&group)
        {
            n.groups.push(group);
        }
    }
    if out.is_empty() {
        out.extend(
            conn.prepare_cached(&format!(
                "SELECT {columns} FROM node n {joined} WHERE n.id = ?1"
            ))?
            .query_row([hadith_id], read)
            .optional()?,
        );
    }
    compare_words(conn, hadith_id, &mut out)?;
    Ok(out)
}

/// Says of each narration whether it has the hadith's words.
fn compare_words(
    conn: &Connection,
    hadith_id: i64,
    narrations: &mut [Narration],
) -> rusqlite::Result<()> {
    let mut text = conn.prepare_cached("SELECT t(content) FROM node WHERE id = ?1")?;
    let mut matn_of = |id: i64| -> rusqlite::Result<Matn> {
        let content: Option<String> = text.query_row([id], |r| r.get(0))?;
        Ok(Matn::read(content.as_deref().unwrap_or_default()))
    };
    if narrations.is_empty() {
        return Ok(());
    }
    let own = matn_of(hadith_id)?;
    if own.is_empty() {
        return Ok(());
    }
    for n in narrations {
        n.same_words = Some(n.id == hadith_id || own.is_near(&matn_of(n.id)?));
    }
    Ok(())
}

/// The hadiths of the matn groups of `hadith_id` that are not in its takhreej groups (the additions of other books),
/// one entry per row of the matn-group table.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn additions(conn: &Connection, hadith_id: i64) -> rusqlite::Result<Vec<i64>> {
    conn.prepare(
        "SELECT m2.hadith_id FROM matn_group_member m1 JOIN matn_group_member m2 ON m2.group_id = m1.group_id
         WHERE m1.hadith_id = ?1
           AND m2.hadith_id NOT IN (SELECT t2.hadith_id FROM takhreej t1 JOIN takhreej t2 ON t2.group_id = t1.group_id WHERE t1.hadith_id = ?1)
         ORDER BY m2.hadith_id, m2.seq",
    )?
    .query_map([hadith_id], |r| r.get(0))?
    .collect()
}

/// The witnesses (شواهد) of a hadith from one man: the first narrator of their chains, and their hadiths.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct Witness {
    /// The man they are from: a Companion, or the Follower a chain begins with.
    pub narrator_id: i64,
    /// His hadiths, by book and then id.
    pub hadith_ids: Vec<i64>,
}

/// The [`additions`] of a hadith by the man each is from («فأما حديث خالد بن
/// الوليد، أخرجه…»): it reads the first narrator of each chain of each addition, the additions by book and then id, and
/// puts a hadith under every man its chains begin with, the men in the order they are met. An addition the data gives no
/// chain is under no man, and is left out.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn witnesses(conn: &Connection, hadith_id: i64) -> rusqlite::Result<Vec<Witness>> {
    let mut ids = additions(conn, hadith_id)?;
    ids.dedup();
    let mut book = conn.prepare_cached("SELECT book_id FROM node WHERE id = ?1")?;
    let mut by_book = Vec::with_capacity(ids.len());
    for id in ids {
        if let Some(of) = book.query_row([id], |r| r.get::<_, i64>(0)).optional()? {
            by_book.push((of, id));
        }
    }
    by_book.sort_unstable();
    let mut men = conn.prepare_cached(
        "SELECT n.narrator_id FROM hadith_isnad h JOIN isnad_narrator n ON n.isnad_id = h.isnad_id AND n.pos = 1
         WHERE h.hadith_id = ?1 ORDER BY h.isnad_id",
    )?;
    let mut out: Vec<Witness> = Vec::new();
    let mut at: HashMap<i64, usize> = HashMap::new();
    for (_, id) in by_book {
        for man in men.query_map([id], |r| r.get::<_, i64>(0))? {
            let man = man?;
            let i = *at.entry(man).or_insert_with(|| {
                out.push(Witness {
                    narrator_id: man,
                    hadith_ids: Vec::new(),
                });
                out.len() - 1
            });
            if out[i].hadith_ids.last() != Some(&id) {
                out[i].hadith_ids.push(id);
            }
        }
    }
    Ok(out)
}

/// The text of a compound matn.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn compound_matn(conn: &Connection, id: i64) -> rusqlite::Result<Option<Option<String>>> {
    conn.query_row(
        "SELECT t(matn) FROM compound_matn WHERE id = ?1",
        [id],
        |r| r.get(0),
    )
    .optional()
}

/// The compound matns of a hadith (rows with an id above 0), one per row.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn compound_ids_of_hadith(conn: &Connection, hadith_id: i64) -> rusqlite::Result<Vec<i64>> {
    conn.prepare("SELECT compound_matn_id FROM takhreej WHERE hadith_id = ?1 AND compound_matn_id > 0 ORDER BY seq")?
        .query_map([hadith_id], |r| r.get(0))?
        .collect()
}

/// The hadith of `book` that every one of `others` also reports (`agreed`), or that none of them reports
/// (`additions`), ascending («متفق وزوائد المصنفات»). The titles of the book, its parts and its chapters are
/// rows of `hadith` too, and no other book reports them, so 4,143 of them are among the 5,841 additions
/// of صحيح البخاري to مسلم: `texts_only` leaves them out.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn compare_books(
    conn: &Connection,
    agreed: bool,
    book: i64,
    others: &[i64],
    texts_only: bool,
) -> rusqlite::Result<Vec<i64>> {
    if others.is_empty() {
        return Ok(Vec::new());
    }
    let marks = vec!["?"; others.len()].join(",");
    let present = format!(
        "(SELECT COUNT(DISTINCT t.book_id) FROM hadith_takhreej_book t WHERE t.node_id = n.id AND t.book_id IN ({marks}))"
    );
    let condition = if agreed {
        format!("{present} = {}", others.len())
    } else {
        format!("{present} = 0")
    };
    let texts = if texts_only { "AND n.is_leaf" } else { "" };
    let sql = format!(
        "SELECT n.id FROM node n JOIN hadith h ON h.node_id = n.id WHERE n.book_id = ? {texts} AND {condition} ORDER BY n.id"
    );
    let mut args: Vec<i64> = others.to_vec();
    args.insert(0, book);
    conn.prepare(&sql)?
        .query_map(rusqlite::params_from_iter(args.iter()), |r| r.get(0))?
        .collect()
}
