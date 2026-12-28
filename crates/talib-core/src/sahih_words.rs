//! What a scholar says of a weak narrator in صحيح البخاري or صحيح مسلم («روى له مسلم مقرونا بغيره»): his card, opened
//! from one of the two, quotes it, so that a reader who meets the red dot there is not left with a question. Of the 18
//! narrators with that dot whom the texts of the two name (Muslim's introduction aside), 14 have such words in the
//! books here. They were picked by hand and read in their places; they are the scholars' own, never the app's. The
//! text, its part and page and its passage are read from the book itself: words that are not there are not quoted.
//!
//! The other four have none: السكسكي (البخاري 2088) and حجاج بن نصير (مسلم 2789) are only said to be narrated from, أبي
//! بن العباس (البخاري 2855) to have one hadith, and of عبد الكريم بن أبي المخارق (البخاري 4313) it is disputed whether he is
//! the man named at all.

use rusqlite::{Connection, OptionalExtension};

use crate::criticism::SayRef;
use crate::markup::{Element, parse};

const BUKHARI: i64 = 1;
const MUSLIM: i64 = 2;

/// The narrator, which of the two it is about, the entry that says it, its author, and the words as they stand there.
const WORDS: [(i64, i64, i64, &str, &str); 14] = [
    // أحمد بن يزيد الورتنيسي
    (
        510,
        BUKHARI,
        506_941,
        "ابن حجر",
        "ولم يرو عنه البخاري إلا حديثا واحدا متابعة",
    ),
    // أسباط أبو اليسع
    (
        543,
        BUKHARI,
        441_199,
        "المزي",
        "روى له البخاري مقرونا بغيره",
    ),
    // أسيد بن زيد الجمال
    (
        714,
        BUKHARI,
        507_835,
        "ابن حجر",
        "وما له في البخاري سوى حديث واحد مقرون بغيره",
    ),
    // أشعث بن سوار
    (
        723,
        MUSLIM,
        465_172,
        "ابن حجر",
        "إنما أخرج له مسلم في المتابعات",
    ),
    // حجاج بن أرطاة
    (1309, MUSLIM, 679_578, "ابن حجر", "أخرج له مسلم مقرونا"),
    // زمعة بن صالح
    (
        2094,
        MUSLIM,
        444_910,
        "المزي",
        "روى له مسلم مقرونا بمحمد بن أبي حفصة",
    ),
    // عبد الله بن عمر العمري
    (3806, MUSLIM, 448_126, "المزي", "روى له مسلم مقرونا بغيره"),
    // عبد الله بن لهيعة
    (
        3868,
        MUSLIM,
        448_285,
        "المزي",
        "روى له مسلم مقرونا بعمرو بن الحارث",
    ),
    // علي بن زيد بن جدعان
    (
        4541,
        MUSLIM,
        450_910,
        "المزي",
        "روى له البخاري في \" الأدب \" ، ومسلم مقرونا بثابت البناني",
    ),
    // عمر بن حمزة العمري: a disagreement, both sides of it in the one passage
    (
        4673,
        MUSLIM,
        622_468,
        "الذهبي",
        "وهو صالح الحديث ، وقد احتج به مسلم . وقال النسائي : ضعيف",
    ),
    // قرة بن عبد الرحمن
    (5203, MUSLIM, 452_670, "المزي", "روى له مسلم مقرونا بغيره"),
    // ليث بن أبي سليم
    (
        5347,
        MUSLIM,
        452_994,
        "المزي",
        "وروى له مسلم مقرونا بأبي إسحاق الشيباني",
    ),
    // يحيى بن أبي زكريا الغساني
    (
        6876,
        BUKHARI,
        524_038,
        "ابن حجر",
        "ما له في البخاري سوى موضع واحد متابعة",
    ),
    // يزيد بن أبي زياد
    (7037, MUSLIM, 457_448, "المزي", "وروى له مسلم مقرونا بغيره"),
];

/// The tags of the passages a reference marks.
const PASSAGES: [&str; 3] = ["نقد", "قول", "رتبة"];

/// What a scholar says of a narrator in one of the two Sahihs.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct SahihWord {
    /// the book it is about: 1 صحيح البخاري, 2 صحيح مسلم
    pub book_id: i64,
    /// his words, as they stand in his book
    pub text: String,
    /// the name he is known by («المزي»)
    pub scholar: String,
    /// where he says it: the part and page of the words themselves, not of the entry's beginning
    pub source: SayRef,
}

/// Where words stand in a text (as characters), whatever the spaces between them.
fn find(text: &str, words: &str) -> Option<(usize, usize)> {
    let words: Vec<char> = words.chars().filter(|c| !c.is_whitespace()).collect();
    let text: Vec<(usize, char)> = text
        .chars()
        .enumerate()
        .filter(|(_, c)| !c.is_whitespace())
        .collect();
    let at = text
        .windows(words.len().max(1))
        .position(|w| w.iter().map(|(_, c)| c).eq(words.iter()))?;
    let end = at + words.len() - 1;
    Some((text[at].0, text[end].0 + 1))
}

fn attribute(e: &Element, name: &str) -> Option<i64> {
    let (_, v) = e.attrs.iter().find(|(k, _)| k.as_str() == name)?;
    v.trim().parse().ok()
}

/// The reference of the words in their entry: `source` as the entry's own, made the words'. `None` when they are not
/// there.
fn placed(mut source: SayRef, content: &str, words: &str) -> Option<SayRef> {
    let elements = parse(content).ok()?;
    let whole = elements.first()?;
    let (start, end) = find(&whole.text, words)?;
    let (start, end) = (start + whole.start as usize, end + whole.start as usize);
    let page = elements
        .iter()
        .rev()
        .find(|e| e.tag == "الصفحات" && e.start as usize <= start);
    if let Some(page) = page {
        source.part = attribute(page, "جزء").or(source.part);
        source.page = attribute(page, "صفحة").or(source.page);
    }
    source.link_ids = elements
        .iter()
        .filter(|e| PASSAGES.contains(&e.tag.as_str()))
        .filter(|e| e.start as usize <= start && end <= e.end as usize)
        .filter_map(|e| e.link()?.parse().ok())
        .collect();
    Some(source)
}

/// What scholars say of a narrator in the two Sahihs; none for most.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn sahih_words(conn: &Connection, narrator: i64) -> rusqlite::Result<Vec<SahihWord>> {
    let mut found = Vec::new();
    for (_, book_id, node, scholar, words) in WORDS.iter().filter(|w| w.0 == narrator) {
        let entry = conn
            .prepare_cached(
                "SELECT n.id, n.book_id, b.title, n.part_num, n.page_num, NULL, NULL, t(n.content)
                 FROM narrator_biography_source s
                 JOIN node n ON n.id = s.service_node_id JOIN book b ON b.id = n.book_id
                 WHERE s.narrator_id = ?1 AND n.id = ?2",
            )?
            .query_row([narrator, *node], |r| {
                Ok((SayRef::read(r, 0)?, r.get::<_, Option<String>>(7)?))
            })
            .optional()?;
        let source =
            entry.and_then(|(source, content)| placed(source, &content.unwrap_or_default(), words));
        if let Some(source) = source {
            found.push(SahihWord {
                book_id: *book_id,
                text: (*words).to_owned(),
                scholar: (*scholar).to_owned(),
                source,
            });
        }
    }
    Ok(found)
}

/// The narrators of the list, for the tests on the real data.
#[must_use]
pub fn narrators() -> Vec<i64> {
    WORDS.iter().map(|w| w.0).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ENTRY: &str = "<مسألة><رقم_الفقرة ربط=\"1\"/>3440 - العمري ، <الصفحات جزء=\"15\" صفحة=\"331\"/>قال قوم . <نه/>\
        <الصفحات جزء=\"15\" صفحة=\"332\"/><نقد ربط=\"48035983\" نوع=\"الراوي\">روى له <علم ربط=\"6116\" نوع=\"ناقد\">مسلم </علم>\
        مقرونا\nبغيره </نقد>، والباقون . <الصفحات جزء=\"15\" صفحة=\"333\"/></مسألة>";

    fn entry() -> SayRef {
        SayRef {
            node_id: 448_126,
            book_id: 48,
            book_title: Some("تهذيب الكمال".into()),
            part: Some(15),
            page: Some(327),
            hadith_number: None,
            link_ids: Vec::new(),
        }
    }

    #[test]
    fn the_words_are_cited_by_their_own_page_and_passage() {
        let got = placed(entry(), ENTRY, "روى له مسلم مقرونا بغيره").unwrap();
        assert_eq!((got.part, got.page), (Some(15), Some(332)));
        assert_eq!(got.link_ids, [48_035_983]);
        // words out of the passage: their page, nothing to mark
        let got = placed(entry(), ENTRY, "قال قوم").unwrap();
        assert_eq!((got.page, got.link_ids), (Some(331), vec![]));
        // before the first page break: the entry's
        let got = placed(entry(), ENTRY, "العمري").unwrap();
        assert_eq!(got.page, Some(327));
    }

    #[test]
    fn words_that_are_not_in_the_entry_are_not_quoted() {
        assert_eq!(placed(entry(), ENTRY, "روى له البخاري مقرونا بغيره"), None);
        assert_eq!(placed(entry(), "<نقد>روى", "روى"), None);
        assert_eq!(placed(entry(), "", "روى"), None);
    }
}
