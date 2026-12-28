//! The services of a hadith and the service texts that explain a hadith, a lexicon item or a verse, and the subjects a
//! text is linked to.

use std::collections::HashSet;

use rusqlite::{Connection, OptionalExtension};

/// A service a hadith has: its bit in `node.services_mask`, its `service_kind.code` and its Arabic name.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct HadithService {
    pub bit: i64,
    pub code: String,
    /// the Arabic name, empty for a code this app does not name
    pub name: String,
}

/// A text of a service book: the node, its book, its part and page (where it is cited), the text decoded and the
/// `ربط` of the passages about the hadith in it, when the data names them (`hadith_service.reserve`: a `<متن>` of the
/// text; none for a lexicon's or a verse's text).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct ServiceText {
    pub book_id: i64,
    pub book_title: Option<String>,
    pub content: Option<String>,
    pub id: i64,
    pub part: Option<i64>,
    pub page: Option<i64>,
    /// The passages to mark in the text: the links of those the hadith's service names (each once), or none.
    pub links: Vec<i64>,
    /// The role the text's markup gives each of those passages that has one (أصل, مخالف, ناسخ or منسوخ: the element
    /// around its `<متن>`), in their order.
    pub roles: Vec<PassageRole>,
}

/// The roles a passage plays in the books of «الربط بالمخالف»: the element the text's markup wraps its `<متن>` in.
/// شرح مشكل الآثار and تأويل مختلف الحديث give the hadith discussed (`أصل`) and those that seem to say otherwise
/// (`مخالف`); الاعتبار في الناسخ والمنسوخ the abrogating (`ناسخ`) and the abrogated (`منسوخ`).
pub const PASSAGE_ROLES: [&str; 4] = ["أصل", "مخالف", "ناسخ", "منسوخ"];

/// A passage of a service text about the hadith and its role there: أصل (the hadith discussed) or مخالف (one that
/// seems to say otherwise), ناسخ (abrogating) or منسوخ (abrogated).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct PassageRole {
    pub link: i64,
    pub role: String,
}

/// A subject (of the topic tree) a text is linked to, its title prefixed by its ancestors' joined by " ‹ ".
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct NodeSubject {
    pub id: i64,
    pub title: String,
}

/// The Arabic names of the services of a hadith, by `service_kind.code`.
const SERVICE_NAMES: &[(&str, &str)] = &[
    ("takhreej", "التخريج"),
    ("compound_matn", "متن مجمع"),
    ("isnad", "الإسناد"),
    ("shawahed", "الشواهد"),
    ("gharib", "غريب الحديث"),
    ("grade", "الحكم على الحديث"),
    ("sharh", "الشرح"),
    ("subjects", "الربط الموضوعي"),
    ("tafsir", "تفسير الآيات"),
    ("biography", "السيرة"),
    ("medicine", "الطب النبوي"),
    ("fiqh", "الاستدلال الفقهي"),
    ("asbab", "أسباب الورود"),
    ("mukhtalaf", "الربط بالمخالف"),
    ("proverbs", "الأمثال"),
    ("qiraat", "القراءات"),
    ("proper_names", "الأعلام"),
    ("countries", "الأماكن والبلدان"),
    ("matn_comparison", "مقارنة متون"),
    ("mudraj", "مدرجات الحديث"),
    ("mutawatir", "المتواتر"),
];

/// The services whose flag content.db keeps but this app does not offer: the narrators of a hadith (`narrators`, the
/// names of its chains' narrators) are in the chain itself (`isnad`), its tree and the cards on the hadith's text.
const NOT_OFFERED: &[&str] = &["narrators"];

/// The services a hadith has: its flags in `services_mask`, with the name and the bit (none for an unknown node), but
/// for those [`NOT_OFFERED`]; «التخريج» also when the takhreej and ilal books speak of it without the flag.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn hadith_services(conn: &Connection, id: i64) -> rusqlite::Result<Vec<HadithService>> {
    let mask: Option<i64> = conn
        .query_row("SELECT services_mask FROM node WHERE id = ?1", [id], |r| {
            r.get(0)
        })
        .optional()?
        .flatten();
    let Some(mask) = mask else {
        return Ok(Vec::new());
    };
    let mut stmt = conn.prepare("SELECT bit, code FROM service_kind ORDER BY bit")?;
    let kinds: Vec<(i64, String)> = stmt
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    // «التخريج» also lists the takhreej and ilal books' passages on the hadith: 6 hadith have them without the flag
    let takhreej_bit = kinds.iter().find(|(_, c)| c == "takhreej").map(|(b, _)| *b);
    let mask = match takhreej_bit {
        Some(bit) if (mask >> bit) & 1 == 0 && has_takhreej_books(conn, id)? => mask | (1 << bit),
        _ => mask,
    };
    Ok(kinds
        .into_iter()
        .filter(|(bit, code)| (mask >> bit) & 1 == 1 && !NOT_OFFERED.contains(&code.as_str()))
        .map(|(bit, code)| {
            let name = SERVICE_NAMES
                .iter()
                .find(|(c, _)| *c == code)
                .map_or("", |(_, n)| *n);
            HadithService {
                bit,
                code,
                name: name.to_owned(),
            }
        })
        .collect())
}

/// Whether the takhreej and ilal books speak of the hadith ([`crate::takhreej::takhreej_books`]).
fn has_takhreej_books(conn: &Connection, id: i64) -> rusqlite::Result<bool> {
    conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM hadith_service WHERE hadith_id = ?1 AND type_id = ?2)",
        [id, crate::takhreej::TAKHREEJ_BOOKS_TYPE],
        |r| r.get(0),
    )
}

/// The service-book texts a hadith has under some service types, each text once, in the order of its first row, with
/// every passage its rows name (`hadith_service.reserve`), each to be marked in the text. A repeated row adds
/// nothing; «الربط بالمخالف» gives each passage of a `مخالف` or a `ناسخ`
/// twice, under type 11 and type 12, and the role is the markup's ([`PassageRole`]).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn service_texts(
    conn: &Connection,
    hadith: i64,
    types: &[i64],
) -> rusqlite::Result<Vec<ServiceText>> {
    let marks = vec!["?"; types.len()].join(",");
    let sql = format!(
        "SELECT service_node_id, nullif(reserve, 0) FROM hadith_service
         WHERE hadith_id = ?1 AND type_id IN ({marks}) ORDER BY seq"
    );
    let mut p: Vec<&dyn rusqlite::ToSql> = vec![&hadith];
    p.extend(types.iter().map(|t| t as &dyn rusqlite::ToSql));
    let rows: Vec<(i64, Option<i64>)> = conn
        .prepare(&sql)?
        .query_map(&p[..], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let mut nodes: Vec<(i64, Vec<i64>)> = Vec::new();
    for (node, link) in rows {
        let at = if let Some(i) = nodes.iter().position(|(n, _)| *n == node) {
            i
        } else {
            nodes.push((node, Vec::new()));
            nodes.len() - 1
        };
        let links = &mut nodes[at].1;
        if let Some(l) = link
            && !links.contains(&l)
        {
            links.push(l);
        }
    }
    let mut stmt = conn.prepare(
        "SELECT n.id, n.book_id, b.title, t(n.content), n.part_num, n.page_num, NULL
         FROM node n JOIN book b ON b.id = n.book_id WHERE n.id = ?1",
    )?;
    let mut out = Vec::with_capacity(nodes.len());
    for (node, links) in nodes {
        let Some(mut text) = stmt.query_row([node], text_row).optional()? else {
            continue;
        };
        text.roles = passage_roles(text.content.as_deref(), &links);
        text.links = links;
        out.push(text);
    }
    Ok(out)
}

/// The `hadith_service` type of the commentaries («الشرح»).
const COMMENTARY_TYPE: i64 = 6;

/// The commentaries of a hadith's «الشرح»: its own, then those of the other hadiths of its
/// takhreej groups, each by id and each text once; a book's together, the books in the order they are met, so that the
/// books that explain the hadith itself come first and its own text is the first of each.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn commentaries(conn: &Connection, hadith: i64) -> rusqlite::Result<Vec<i64>> {
    let row = |r: &rusqlite::Row<'_>| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?));
    let mut own = conn.prepare_cached(
        "SELECT DISTINCT s.service_node_id, n.book_id FROM hadith_service s JOIN node n ON n.id = s.service_node_id
         WHERE s.hadith_id = ?1 AND s.type_id = ?2 ORDER BY s.service_node_id",
    )?;
    // CROSS JOIN keeps the order: from the hadith's groups to their hadiths, then to their texts
    let mut others = conn.prepare_cached(
        "SELECT DISTINCT s.service_node_id, n.book_id FROM takhreej t1 CROSS JOIN takhreej t2 ON t2.group_id = t1.group_id
         CROSS JOIN hadith_service s ON s.hadith_id = t2.hadith_id AND s.type_id = ?2 JOIN node n ON n.id = s.service_node_id
         WHERE t1.hadith_id = ?1 AND t2.hadith_id <> ?1 ORDER BY s.service_node_id",
    )?;
    let mut seen = HashSet::new();
    let mut books: Vec<(i64, Vec<i64>)> = Vec::new();
    for found in own
        .query_map([hadith, COMMENTARY_TYPE], row)?
        .chain(others.query_map([hadith, COMMENTARY_TYPE], row)?)
    {
        let (text, book) = found?;
        if !seen.insert(text) {
            continue;
        }
        match books.iter_mut().find(|(b, _)| *b == book) {
            Some((_, texts)) => texts.push(text),
            None => books.push((book, vec![text])),
        }
    }
    Ok(books.into_iter().flat_map(|(_, texts)| texts).collect())
}

/// The tags of [`PASSAGE_ROLES`] as they open in a text, to parse only a text that has one.
const ROLE_OPENERS: [&str; 4] = ["<أصل>", "<مخالف>", "<ناسخ>", "<منسوخ>"];

/// The roles of the passages (by link) the markup wraps in one of [`PASSAGE_ROLES`], in the links' order.
fn passage_roles(content: Option<&str>, links: &[i64]) -> Vec<PassageRole> {
    let Some(content) = content else {
        return Vec::new();
    };
    if links.is_empty() || !ROLE_OPENERS.iter().any(|o| content.contains(o)) {
        return Vec::new();
    }
    let Ok(elements) = crate::markup::parse(content) else {
        return Vec::new();
    };
    links
        .iter()
        .filter_map(|&link| {
            let want = link.to_string();
            let matn = elements
                .iter()
                .find(|e| e.tag == "متن" && e.link() == Some(want.as_str()))?;
            let parent = elements.get(matn.parent? as usize)?;
            PASSAGE_ROLES
                .contains(&parent.tag.as_str())
                .then(|| PassageRole {
                    link,
                    role: parent.tag.clone(),
                })
        })
        .collect()
}

/// A text from the columns [`texts`] names, without roles.
fn text_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<ServiceText> {
    let id = r.get(0)?;
    Ok(ServiceText {
        id,
        book_id: r.get(1)?,
        book_title: r.get(2)?,
        content: r
            .get::<_, Option<String>>(3)?
            .map(|c| crate::not_names::clear(id, c)),
        part: r.get(4)?,
        page: r.get(5)?,
        links: r.get::<_, Option<i64>>(6)?.into_iter().collect(),
        roles: Vec::new(),
    })
}

/// The texts a query reads: its columns are the node, its book and the book's title, the text, its part and page, and
/// the link of the passage (or NULL).
fn texts(
    conn: &Connection,
    sql: &str,
    params: &[&dyn rusqlite::ToSql],
) -> rusqlite::Result<Vec<ServiceText>> {
    conn.prepare(sql)?.query_map(params, text_row)?.collect()
}

/// The texts that describe an item of a lexicon (1 غريب, 2 أعلام, 3 بلدان), in node order.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn lexicon_texts(
    conn: &Connection,
    lexicon: i64,
    item: i64,
) -> rusqlite::Result<Vec<ServiceText>> {
    let lex = lexicon.to_string();
    texts(
        conn,
        "SELECT n.id, n.book_id, b.title, t(n.content), n.part_num, n.page_num, NULL FROM lexicon_description d JOIN node n ON n.id = d.service_node_id
         JOIN book b ON b.id = n.book_id WHERE d.lexicon_id = ?1 AND d.item_id = ?2 ORDER BY n.id",
        &[&lex, &item],
    )
}

/// The service texts that explain a verse of the Quran (its tafsir) or, with `readings`, its readings.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn ayah_texts(
    conn: &Connection,
    ayah: i64,
    readings: bool,
) -> rusqlite::Result<Vec<ServiceText>> {
    let table = if readings {
        "ayah_qiraat_service"
    } else {
        "ayah_service"
    };
    texts(
        conn,
        &format!(
            "SELECT n.id, n.book_id, b.title, t(n.content), n.part_num, n.page_num, NULL FROM {table} d JOIN node n ON n.id = d.service_node_id
             JOIN book b ON b.id = n.book_id WHERE d.ayah_id = ?1 ORDER BY n.id"
        ),
        &[&ayah],
    )
}

/// The subjects (topic tree) a text node is linked to, by subject id.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn subjects_of_node(conn: &Connection, node: i64) -> rusqlite::Result<Vec<NodeSubject>> {
    let ids: Vec<i64> = conn
        .prepare(
            "SELECT DISTINCT subject_id FROM subject_hit WHERE node_id = ?1 ORDER BY subject_id",
        )?
        .query_map([node], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    let mut up = conn.prepare_cached("SELECT title, parent_id FROM subject WHERE id = ?1")?;
    let mut out = Vec::new();
    for id in ids {
        let mut titles = Vec::new();
        // the ancestors up to a root; a cycle in the tree ends the walk instead of looping
        let mut seen = HashSet::new();
        let mut cur = Some(id);
        while let Some(i) = cur.filter(|i| seen.insert(*i)) {
            let row: Option<(Option<String>, Option<i64>)> = up
                .query_row([i], |r| Ok((r.get(0)?, r.get(1)?)))
                .optional()?;
            let Some((title, parent)) = row else { break };
            titles.push(title.unwrap_or_default());
            cur = parent.filter(|p| *p != 0);
        }
        titles.reverse();
        out.push(NodeSubject {
            id,
            title: titles.join(" ‹ "),
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn role(link: i64, role: &str) -> PassageRole {
        PassageRole {
            link,
            role: role.to_owned(),
        }
    }

    /// Hadith 11's text in شرح مشكل الآثار (node 297560), shortened: four `أصل` passages and its own, the `مخالف`.
    const MUSHKIL: &str = "باب. ( <أصل><متن ربط=\"85000775\" نوع=\"مرفوع\">إذا هلك كسرى</متن></أصل>) . \
        قال : ( <مخالف><متن ربط=\"85000771\" نوع=\"مرفوع\">أن رسول الله</متن></مخالف>) . \
        <متن ربط=\"85000770\">بلا دور</متن> <أصل>قبل <متن ربط=\"85000769\">ليس أوله</متن></أصل>";

    #[test]
    fn a_passage_s_role_is_the_element_around_its_matn() {
        assert_eq!(
            passage_roles(Some(MUSHKIL), &[85000771, 85000775]),
            [role(85000771, "مخالف"), role(85000775, "أصل")]
        );
        // a matn wrapped in no role, a link the text lacks: no role; the role's element need not start with the matn
        assert_eq!(
            passage_roles(Some(MUSHKIL), &[85000770, 1, 85000769]),
            [role(85000769, "أصل")]
        );
    }

    #[test]
    fn the_abrogating_and_the_abrogated_are_roles_too() {
        let text = "<منسوخ><متن ربط=\"7\">أ</متن></منسوخ> ثم <ناسخ><متن ربط=\"8\">ب</متن></ناسخ>";
        assert_eq!(
            passage_roles(Some(text), &[8, 7]),
            [role(8, "ناسخ"), role(7, "منسوخ")]
        );
    }

    #[test]
    fn no_roles_without_a_passage_or_a_role_s_tag() {
        assert_eq!(passage_roles(Some(MUSHKIL), &[]), []);
        assert_eq!(passage_roles(None, &[85000771]), []);
        assert_eq!(
            passage_roles(Some("<قول><متن ربط=\"5\">نص</متن></قول>"), &[5]),
            []
        );
        // not well-formed: nothing to tell
        assert_eq!(
            passage_roles(Some("<أصل><متن ربط=\"5\">نص</أصل>"), &[5]),
            []
        );
    }
}
