//! The same hadith in other books, for «متفق» of مقارنة المصنفات: beside each hadith of a book, those of the other books
//! that share a takhreej group with it, the nearest text first. `compare_books` counts a hadith as agreed by its row in
//! `hadith_takhreej_book`, which holds exactly the books of its groups, so every agreed hadith has its counterpart, but
//! for eight whose groups the data lacks (`domain_real`: every_agreed_hadith_has_its_counterpart).

use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};

use rusqlite::{Connection, OptionalExtension, Row, params_from_iter};

use crate::matn_comparison;
use crate::search::lexical::letters_and_marks;

/// A hadith and where it stands: its book, its printed number, its part and page.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct HadithPlace {
    pub id: i64,
    pub book_id: i64,
    pub number: Option<String>,
    pub part: Option<i64>,
    pub page: Option<i64>,
}

/// The same hadith in another book.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct Counterpart {
    #[serde(flatten)]
    pub place: HadithPlace,
    /// How its text stands to the hadith's («بمثله مختصرا.»), as the data's comparison of the matns says; null when the
    /// two were not compared, or the comparison says nothing.
    pub note: Option<String>,
}

/// A hadith with its counterparts in the books asked.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct Counterparts {
    #[serde(flatten)]
    pub place: HadithPlace,
    /// By book, in the order asked; in a book the nearest text first.
    pub counterparts: Vec<Counterpart>,
}

/// The sort the data gives «من غير ذكر هذا اللفظ.», the farthest text; and what one not compared, or compared without a
/// word (sort 100), counts as: after every text that has the wording or its meaning, before the farthest.
const FARTHEST: i64 = 54;
const NOT_SAID: i64 = 53;

fn place(r: &Row<'_>) -> rusqlite::Result<HadithPlace> {
    Ok(HadithPlace {
        id: r.get(0)?,
        book_id: r.get(1)?,
        number: r.get(2)?,
        part: r.get(3)?,
        page: r.get(4)?,
    })
}

/// Each of the hadiths, in the order asked (an unknown one is left out), with those of `books` that share a takhreej
/// group with it: by the data's comparison of the matns (`matn_comparison`, «بلفظه» before «بمثله» before «بنحوه» before
/// «بمعناه»), those alike in it by the words they share, then as the book has them.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn counterparts(
    conn: &Connection,
    hadiths: &[i64],
    books: &[i64],
) -> rusqlite::Result<Vec<Counterparts>> {
    let mut one = conn.prepare_cached(
        "SELECT n.id, n.book_id, h.numbering_print1, n.part_num, n.page_num
         FROM node n JOIN hadith h ON h.node_id = n.id WHERE n.id = ?1",
    )?;
    let marks = vec!["?"; books.len()].join(",");
    // from the hadith's groups to their hadiths (CROSS JOIN keeps the order): SQLite would read all of a book first
    let mut sharing = conn.prepare(&format!(
        "SELECT DISTINCT n.id, n.book_id, h.numbering_print1, n.part_num, n.page_num
         FROM takhreej t1 CROSS JOIN takhreej t2 ON t2.group_id = t1.group_id CROSS JOIN node n ON n.id = t2.hadith_id
         CROSS JOIN hadith h ON h.node_id = n.id
         WHERE t1.hadith_id = ? AND n.id <> t1.hadith_id AND n.book_id IN ({marks})"
    ))?;
    // the hadiths of a page are often of one group: a text is read once for all of them
    let mut words = HashMap::new();
    let mut out = Vec::with_capacity(hadiths.len());
    for &id in hadiths {
        let Some(place_of) = one.query_row([id], place).optional()? else {
            continue;
        };
        let found = sharing
            .query_map(params_from_iter(std::iter::once(&id).chain(books)), place)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        out.push(Counterparts {
            place: place_of,
            counterparts: nearest_first(conn, id, books, found, &mut words)?,
        });
    }
    Ok(out)
}

fn nearest_first(
    conn: &Connection,
    hadith: i64,
    books: &[i64],
    found: Vec<HadithPlace>,
    words: &mut HashMap<i64, Words>,
) -> rusqlite::Result<Vec<Counterpart>> {
    // the first comparison of each, as «مقارنة متون» lists them
    let mut said: HashMap<i64, (i64, Option<String>)> = HashMap::new();
    let asked: HashSet<i64> = found.iter().map(|p| p.id).collect();
    let mut note = conn.prepare_cached("SELECT text FROM matn_comparison_note WHERE id = ?1")?;
    for p in matn_comparison::pairs(conn, hadith)? {
        let Some(slave) = p.slave.filter(|s| asked.contains(s)) else {
            continue;
        };
        if let Entry::Vacant(e) = said.entry(slave) {
            let text: Option<String> = match p.note {
                Some(id) => note.query_row([id], |r| r.get(0)).optional()?,
                None => None,
            };
            let rank = p.sort.filter(|s| *s <= FARTHEST).unwrap_or(NOT_SAID);
            e.insert((rank, text.filter(|n| !n.trim().is_empty())));
        }
    }
    let mut rows: Vec<(usize, i64, f64, Counterpart)> = found
        .into_iter()
        .map(|place| {
            let (rank, note) = said.remove(&place.id).unwrap_or((NOT_SAID, None));
            let book = books.iter().position(|b| *b == place.book_id);
            (
                book.unwrap_or(books.len()),
                rank,
                0.0,
                Counterpart { place, note },
            )
        })
        .collect();
    // the texts are read only where the data puts two of a book at one rank
    let mut alike: HashMap<(usize, i64), usize> = HashMap::new();
    for (book, rank, ..) in &rows {
        *alike.entry((*book, *rank)).or_default() += 1;
    }
    if alike.values().any(|n| *n > 1) {
        read_words(conn, hadith, words)?;
        for (book, rank, share, c) in &mut rows {
            if alike.get(&(*book, *rank)).is_some_and(|n| *n > 1) {
                read_words(conn, c.place.id, words)?;
                *share = shared(&words[&hadith], &words[&c.place.id]);
            }
        }
    }
    rows.sort_by(|a, b| {
        (a.0, a.1)
            .cmp(&(b.0, b.1))
            .then(b.2.total_cmp(&a.2))
            .then(a.3.place.id.cmp(&b.3.place.id))
    });
    Ok(rows.into_iter().map(|r| r.3).collect())
}

/// The words of a matn, each with how often it comes.
type Words = HashMap<String, usize>;

fn read_words(conn: &Connection, id: i64, words: &mut HashMap<i64, Words>) -> rusqlite::Result<()> {
    if let Entry::Vacant(e) = words.entry(id) {
        let content: Option<String> = conn
            .prepare_cached("SELECT t(content) FROM node WHERE id = ?1")?
            .query_row([id], |r| r.get(0))?;
        e.insert(matn_words(&content.unwrap_or_default()));
    }
    Ok(())
}

/// The words of the matn the markup tags (`<متن>`), their letters alone and one form of alef, ya and ta marbuta;
/// none for a text without one («بنحوه»).
fn matn_words(markup: &str) -> Words {
    let mut words = HashMap::new();
    let mut depth = 0usize;
    let mut matn = String::new();
    for part in markup.split('<') {
        // the first part, before any tag, has no «>» of a tag
        let (tag, after) = part.split_once('>').unwrap_or(("", part));
        let closes = tag.starts_with('/');
        let name = tag.trim_start_matches('/').split([' ', '/']).next();
        if name == Some("متن") && !tag.ends_with('/') {
            depth = if closes {
                depth.saturating_sub(1)
            } else {
                depth + 1
            };
        }
        if depth > 0 {
            matn.push_str(after);
        }
    }
    for word in
        matn.split(|c: char| c.is_whitespace() || c.is_ascii_punctuation() || "،؛؟«»".contains(c))
    {
        let letters: String = letters_and_marks(word)
            .letters
            .chars()
            .map(|c| match c {
                'أ' | 'إ' | 'آ' | 'ٱ' => 'ا',
                'ى' => 'ي',
                'ة' => 'ه',
                c => c,
            })
            .collect();
        if !letters.is_empty() {
            *words.entry(letters).or_default() += 1;
        }
    }
    words
}

/// How much of two texts is the same words, from 0 to 1.
fn shared(a: &Words, b: &Words) -> f64 {
    let all: usize = a.values().chain(b.values()).sum();
    if all == 0 {
        return 0.0;
    }
    let both: usize = a
        .iter()
        .map(|(w, n)| (*n).min(b.get(w).copied().unwrap_or(0)))
        .sum();
    2.0 * both as f64 / all as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    fn conn() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.create_scalar_function(
            "t",
            1,
            rusqlite::functions::FunctionFlags::SQLITE_DETERMINISTIC,
            |c| c.get::<Option<String>>(0),
        )
        .unwrap();
        conn.execute_batch(
            "CREATE TABLE node (id INTEGER PRIMARY KEY, book_id, content, part_num, page_num);
             CREATE TABLE hadith (node_id INTEGER PRIMARY KEY, numbering_print1);
             CREATE TABLE takhreej (hadith_id, seq, group_id);
             CREATE TABLE matn_comparison (master_id INTEGER PRIMARY KEY, pairs);
             CREATE TABLE matn_comparison_note (id INTEGER PRIMARY KEY, text);
             INSERT INTO matn_comparison_note VALUES (1, 'بمثله.'), (2, 'من غير ذكر هذا اللفظ.'), (3, ' ');
             INSERT INTO node VALUES
               (10, 1, 'حدثنا <متن ربط=\"1\">إِنَّمَا الأعمال بالنيات</متن>', 1, 5),
               (11, 1, 'لا نظير له', 1, 6),
               (20, 2, 'بنحوه', 3, 40),
               (21, 2, '<متن>الأعمال بالنية</متن>', 3, 41),
               (22, 2, '<متن>إنما الأعمال بالنيات</متن>', 3, 42),
               (23, 2, '<متن>لا شيء من ذلك</متن>', 3, 43),
               (24, 2, '<متن>العمل بالنية</متن>', 3, 44),
               (30, 3, '<متن>إنما الأعمال</متن>', 1, 1),
               (31, 3, 'فيه', 1, 2);
             INSERT INTO hadith SELECT id, id || ' ' FROM node WHERE id <> 31;
             INSERT INTO takhreej VALUES (10, 1, 7), (10, 2, 7), (10, 3, 8), (20, 1, 7), (21, 1, 7), (22, 1, 8), (22, 2, 7),
               (23, 1, 7), (24, 1, 7), (30, 1, 7), (31, 1, 7);",
        )
        .unwrap();
        let pair = |slave, note, sort| matn_comparison::Pair {
            slave: Some(slave),
            note: Some(note),
            sort: Some(sort),
        };
        conn.execute(
            "INSERT INTO matn_comparison VALUES (10, ?1)",
            [matn_comparison::pack(&[
                pair(23, 2, 54),
                pair(24, 1, 18),
                pair(24, 2, 54),
                pair(21, 3, 100),
            ])],
        )
        .unwrap();
        conn
    }

    fn ids(c: &Counterparts) -> Vec<i64> {
        c.counterparts.iter().map(|x| x.place.id).collect()
    }

    #[test]
    fn the_nearest_comes_first_each_once() {
        let found = counterparts(&conn(), &[10], &[2]).unwrap();
        // 24 the data calls «بمثله»; 22, 21 and 20 it says nothing of: by the words they share, the one without a matn
        // last; 23 does not have the wording
        assert_eq!(ids(&found[0]), [24, 22, 21, 20, 23]);
        let notes: Vec<_> = found[0]
            .counterparts
            .iter()
            .map(|c| c.note.as_deref())
            .collect();
        assert_eq!(
            notes,
            [
                Some("بمثله."),
                None,
                None,
                None,
                Some("من غير ذكر هذا اللفظ.")
            ]
        );
        assert_eq!(
            found[0].counterparts[0].place,
            HadithPlace {
                id: 24,
                book_id: 2,
                number: Some("24 ".into()),
                part: Some(3),
                page: Some(44)
            }
        );
    }

    #[test]
    fn the_books_and_the_hadiths_are_in_the_order_asked() {
        let found = counterparts(&conn(), &[11, 99, 10], &[3, 2]).unwrap();
        assert_eq!(
            found.iter().map(|c| c.place.id).collect::<Vec<_>>(),
            [11, 10]
        );
        assert!(found[0].counterparts.is_empty());
        // 31 is no hadith
        assert_eq!(ids(&found[1]), [30, 24, 22, 21, 20, 23]);
        assert!(
            counterparts(&conn(), &[10], &[]).unwrap()[0]
                .counterparts
                .is_empty()
        );
    }

    #[test]
    fn the_words_are_the_matns_alone_without_their_marks() {
        let words = matn_words(
            "قال <راوي ربط=\"1\">مالك</راوي> <متن_مخفي/><متن ربط=\"2\"><طرف>إِلَى، إلى</طرف> الجنة</متن> بعده",
        );
        assert_eq!(
            words,
            HashMap::from([("الي".to_owned(), 2), ("الجنه".to_owned(), 1)])
        );
        assert!((shared(&words, &words) - 1.0).abs() < 1e-9);
        assert!(shared(&words, &HashMap::new()).abs() < 1e-9);
        assert!(shared(&HashMap::new(), &HashMap::new()).abs() < 1e-9);
    }
}
