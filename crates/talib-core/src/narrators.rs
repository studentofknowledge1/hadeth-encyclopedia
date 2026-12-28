//! Narrators: the record of one narrator.

use std::collections::HashMap;

use rusqlite::{Connection, OptionalExtension};

use crate::mentions::Kind;

/// A narrator, scholar or name, with every field.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct Narrator {
    pub id: i64,
    pub name: Option<String>,
    pub short_name: Option<String>,
    pub fame_name: Option<String>,
    pub kunya: Option<String>,
    pub laqab: Option<String>,
    pub nasab: Option<String>,
    pub tabaqa: Option<String>,
    pub tabaqa_num: Option<i64>,
    pub birth_year: Option<String>,
    pub death_year: Option<String>,
    pub death_year_num: Option<i64>,
    pub birth_city: Option<String>,
    pub death_city: Option<String>,
    pub living_city: Option<String>,
    pub kinship: Option<String>,
    pub madhhab: Option<String>,
    pub journey_city: Option<String>,
    pub journey_date: Option<String>,
    pub rank_ibn_hajar: Option<String>,
    pub rank_dhahabi: Option<String>,
    pub hadiths_count: Option<i64>,
    pub notes: Option<String>,
    pub is_narrator: Option<bool>,
    pub is_scholar: Option<bool>,
    pub is_noun: Option<bool>,
    pub is_for_work: Option<bool>,
    pub is_ambiguous: Option<bool>,
    pub has_narrations: Option<bool>,
    /// The books the narrator appears in, ascending.
    pub book_ids: Vec<i64>,
    /// The grade read from Ibn Hajar's words (al-Dhahabi's where Ibn Hajar has none).
    pub grade: crate::taqrib::Verdict,
    /// What scholars say of a weak narrator in صحيح البخاري or صحيح مسلم, with where they say it, read for one narrator
    /// (`GET /v1/narrators/{id}`). Not said when there is nothing
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sahih_words: Vec<crate::sahih_words::SahihWord>,
}

/// One narrator by id.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn narrator(conn: &Connection, id: i64) -> rusqlite::Result<Option<Narrator>> {
    let row = conn
        .prepare_cached(
            "SELECT id, name, short_name, fame_name, kunya, laqab, nasab, tabaqa, tabaqa_num, birth_year, death_year,
                    death_year_num, birth_city, death_city, living_city, kinship, madhhab, journey_city, journey_date,
                    rank_ibn_hajar, rank_dhahabi, hadiths_count, t(notes), is_narrator, is_scholar, is_noun,
                    is_for_work, is_ambiguous, has_narrations
             FROM narrator WHERE id = ?1",
        )?
        .query_row([id], |r| {
                Ok(Narrator {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    short_name: r.get(2)?,
                    fame_name: r.get(3)?,
                    kunya: r.get(4)?,
                    laqab: r.get(5)?,
                    nasab: r.get(6)?,
                    tabaqa: r.get(7)?,
                    tabaqa_num: r.get(8)?,
                    birth_year: r.get(9)?,
                    death_year: r.get(10)?,
                    death_year_num: r.get(11)?,
                    birth_city: r.get(12)?,
                    death_city: r.get(13)?,
                    living_city: r.get(14)?,
                    kinship: r.get(15)?,
                    madhhab: r.get(16)?,
                    journey_city: r.get(17)?,
                    journey_date: r.get(18)?,
                    rank_ibn_hajar: r.get(19)?,
                    rank_dhahabi: r.get(20)?,
                    hadiths_count: r.get(21)?,
                    notes: r.get(22)?,
                    is_narrator: r.get(23)?,
                    is_scholar: r.get(24)?,
                    is_noun: r.get(25)?,
                    is_for_work: r.get(26)?,
                    is_ambiguous: r.get(27)?,
                    has_narrations: r.get(28)?,
                    book_ids: Vec::new(),
                    grade: crate::taqrib::Verdict::NONE,
                    sahih_words: Vec::new(),
                })
            })
        .optional()?;
    let Some(mut n) = row else {
        return Ok(None);
    };
    n.rank_ibn_hajar = crate::taqrib::his_words(id, n.rank_ibn_hajar.take());
    n.grade = crate::taqrib::or_from_biography(
        conn,
        id,
        crate::taqrib::verdict_for(
            id,
            n.rank_ibn_hajar.as_deref(),
            n.rank_dhahabi.as_deref(),
            n.tabaqa.as_deref(),
        ),
    )?;
    n.book_ids = conn
        .prepare_cached(
            "SELECT book_id FROM narrator_book WHERE narrator_id = ?1 ORDER BY book_id",
        )?
        .query_map([id], |r| r.get(0))?
        .collect::<Result<_, _>>()?;
    Ok(Some(n))
}

/// A teacher-student link with the number of hadiths narrated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct TeacherLink {
    pub student_id: i64,
    pub teacher_id: i64,
    pub hadiths_count: Option<i64>,
}

fn links(conn: &Connection, sql: &str, id: i64) -> rusqlite::Result<Vec<TeacherLink>> {
    conn.prepare(sql)?
        .query_map([id], |r| {
            Ok(TeacherLink {
                student_id: r.get(0)?,
                teacher_id: r.get(1)?,
                hadiths_count: r.get(2)?,
            })
        })?
        .collect()
}

/// The teachers of a narrator, by id.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn teachers_of(conn: &Connection, student_id: i64) -> rusqlite::Result<Vec<TeacherLink>> {
    links(
        conn,
        "SELECT student_id, teacher_id, hadiths_count FROM narrator_teacher WHERE student_id = ?1 ORDER BY teacher_id",
        student_id,
    )
}

/// The students of a narrator, by id.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn students_of(conn: &Connection, teacher_id: i64) -> rusqlite::Result<Vec<TeacherLink>> {
    links(
        conn,
        "SELECT student_id, teacher_id, hadiths_count FROM narrator_teacher WHERE teacher_id = ?1 ORDER BY student_id",
        teacher_id,
    )
}

/// The hadiths a student narrates from a teacher, as node ids, ascending: those with a chain in which the teacher
/// comes right before the student (`isnad_narrator.pos` counts from the Prophet's end), each once whatever the
/// number of its chains that do, and only those in `node` (whose texts can be read). These are the hadiths
/// `narrator_teacher.hadiths_count` counts, but for two flaws of the real data: hadith 1910425 has chains and no
/// node, so the 8 links of its chains are counted one more than here; 109125 from 109109 is counted 0 for the
/// hadith 326861. Indexes only (the student's chains by `ix_isnad_narrator_narrator_id`, the teacher by the same
/// at his place in each): about 1 ms a link, 25 ms the longest (10,846 hadiths).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn hadiths_from(
    conn: &Connection,
    student_id: i64,
    teacher_id: i64,
) -> rusqlite::Result<Vec<i64>> {
    conn.prepare_cached(
        "SELECT DISTINCT hi.hadith_id FROM isnad_narrator s
         JOIN isnad_narrator t ON t.isnad_id = s.isnad_id AND t.pos = s.pos - 1
         JOIN hadith_isnad hi ON hi.isnad_id = s.isnad_id
         JOIN node n ON n.id = hi.hadith_id
         WHERE s.narrator_id = ?1 AND t.narrator_id = ?2 ORDER BY hi.hadith_id",
    )?
    .query_map([student_id, teacher_id], |r| r.get(0))?
    .collect()
}

/// A form of transmission (حدثنا, أخبرنا, عن …) with which a student took from a teacher, and the hadiths in which
/// he did.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct PairForm {
    /// The form (`tahdith_form.id`); none where the chain gives the pair no form.
    pub form_id: Option<i64>,
    /// Its words («حدثنا», «عن», «غير محدد» for the form 0).
    pub name: Option<String>,
    /// The hadiths, as node ids, ascending: those with a chain in which the student took from the teacher with it.
    pub hadith_ids: Vec<i64>,
}

/// The forms of transmission with which a student took from a teacher, with their hadiths, the most hadiths first
/// (a tie by the form's id, none last). A chain's tahdith chain (`hadith_isnad.tahdith_chain_id`) holds the same
/// narrators at the same places as the chain (every one of the 341,289 rows of the real data), and with each the form
/// with which the one after him took from him (`tahdith_chain_item.form_id` at the teacher's place): so these are the
/// hadiths of [`hadiths_from`], each under the forms of its chains (a hadith of two chains, one «حدثنا» and one «عن»,
/// under both). Indexes only: 15 ms for al-A'mash from إبراهيم النخعي (2,020 hadiths), 34 ms for the largest link
/// (10,846).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn forms_from(
    conn: &Connection,
    student_id: i64,
    teacher_id: i64,
) -> rusqlite::Result<Vec<PairForm>> {
    let mut stmt = conn.prepare_cached(
        "SELECT t.form_id, f.name, hi.hadith_id FROM tahdith_chain_item s
         JOIN tahdith_chain_item t ON t.chain_id = s.chain_id AND t.pos = s.pos - 1
         JOIN hadith_isnad hi ON hi.tahdith_chain_id = s.chain_id
         JOIN node n ON n.id = hi.hadith_id
         LEFT JOIN tahdith_form f ON f.id = t.form_id
         WHERE s.narrator_id = ?1 AND t.narrator_id = ?2
         GROUP BY t.form_id, hi.hadith_id ORDER BY t.form_id, hi.hadith_id",
    )?;
    let rows = stmt.query_map([student_id, teacher_id], |r| {
        Ok((
            r.get::<_, Option<i64>>(0)?,
            r.get::<_, Option<String>>(1)?,
            r.get::<_, i64>(2)?,
        ))
    })?;
    let mut forms: Vec<PairForm> = Vec::new();
    for row in rows {
        let (form_id, name, hadith) = row?;
        match forms.last_mut() {
            Some(f) if f.form_id == form_id => f.hadith_ids.push(hadith),
            _ => forms.push(PairForm {
                form_id,
                name,
                hadith_ids: vec![hadith],
            }),
        }
    }
    forms.sort_by(|a, b| {
        b.hadith_ids
            .len()
            .cmp(&a.hadith_ids.len())
            .then_with(|| a.form_id.is_none().cmp(&b.form_id.is_none()))
            .then_with(|| a.form_id.cmp(&b.form_id))
    });
    Ok(forms)
}

/// A narrator's hadiths, as node ids, ascending: those with a chain he is in (`isnad_narrator`), each once whatever
/// the number of its chains that hold him, and only hadith nodes (a chain's hadith that is not in `hadith`, 2 of
/// 341,289 rows of the real data, is left out, as in [`hadiths_from`]). The source of «الروايات», its count in the
/// narrator's header and the teachers' and students' counts alike: a hadith whose text names him but whose chains do
/// not hold him is not one of them ([`mentions`]), and a hadith that takes the chain of the one before it
/// («قال:») is. Indexes only: 25 ms for أبو هريرة's 25,515, under 1 ms for most.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn chain_hadiths(conn: &Connection, narrator_id: i64) -> rusqlite::Result<Vec<i64>> {
    conn.prepare_cached(
        "SELECT DISTINCT hi.hadith_id FROM isnad_narrator s
         JOIN hadith_isnad hi ON hi.isnad_id = s.isnad_id
         JOIN hadith h ON h.node_id = hi.hadith_id
         WHERE s.narrator_id = ?1 ORDER BY hi.hadith_id",
    )?
    .query_map([narrator_id], |r| r.get(0))?
    .collect()
}

/// How many [`chain_hadiths`] a narrator has, without reading them out.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn chain_hadith_count(conn: &Connection, narrator_id: i64) -> rusqlite::Result<i64> {
    conn.prepare_cached(
        "SELECT count(DISTINCT hi.hadith_id) FROM isnad_narrator s
         JOIN hadith_isnad hi ON hi.isnad_id = s.isnad_id
         JOIN hadith h ON h.node_id = hi.hadith_id
         WHERE s.narrator_id = ?1",
    )?
    .query_row([narrator_id], |r| r.get(0))
}

/// The books of a narrator's [`chain_hadiths`]: `(book id, title, how many of them are of the book)`, by book id.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn chain_books(
    conn: &Connection,
    narrator_id: i64,
) -> rusqlite::Result<Vec<(i64, Option<String>, i64)>> {
    crate::markup_index::books_of_nodes(conn, &chain_hadiths(conn, narrator_id)?)
}

/// A narrator's [`chain_hadiths`] of one book, ascending: as many as [`chain_books`] counts for it.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn chain_hadiths_in_book(
    conn: &Connection,
    narrator_id: i64,
    book_id: i64,
) -> rusqlite::Result<Vec<i64>> {
    crate::markup_index::nodes_in_book(conn, &chain_hadiths(conn, narrator_id)?, book_id)
}

/// A hadith whose text names a narrator none of its recorded chains holds, and how it names him.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct NamedIn {
    pub node_id: i64,
    pub kind: Kind,
}

/// The hadiths whose text names a narrator (`<راوي ربط="N">`) and whose recorded chains do not hold him, each ascending
/// by node id.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct Mentions {
    /// Those that mention him in what they tell («أن أبا بكر اشترى بلالا»): «ذُكر في المتن».
    pub mentioned: Vec<NamedIn>,
    /// The others: a narrator of a further chain the text brings, of a follow-up, or one whose own saying is the
    /// report. He is not mentioned in them, and they are not among his [`chain_hadiths`] either.
    pub others: Vec<NamedIn>,
}

/// The hadiths that name a narrator in their text only, apart from his [`chain_hadiths`], told by how they name him
/// ([`crate::mentions`]). The texts are read, not only the index: under 1 ms for most, for أبو هريرة 62 texts. The
/// records that stand for an unknown man ([`crate::mentions::PLACEHOLDERS`]) are no men and have none.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails; a damaged list is reported as a conversion failure.
pub fn mentions(conn: &Connection, narrator_id: i64) -> rusqlite::Result<Mentions> {
    let mut found = Mentions::default();
    if crate::mentions::PLACEHOLDERS.contains(&narrator_id) {
        return Ok(found);
    }
    let named = crate::markup_index::narrator_text_hadiths(conn, narrator_id)?;
    if named.is_empty() {
        return Ok(found);
    }
    let chains = chain_hadiths(conn, narrator_id)?;
    let mut text = conn.prepare_cached("SELECT t(content) FROM node WHERE id = ?1")?;
    // both ascending: one walk
    let mut c = chains.iter().peekable();
    for node_id in named {
        while c.next_if(|&&x| x < node_id).is_some() {}
        if c.peek() == Some(&&node_id) {
            continue;
        }
        let markup: Option<String> = text
            .query_row([node_id], |r| r.get(0))
            .optional()?
            .flatten();
        // a text that does not name him where the index says so: not decided, so not lost
        let kind = markup
            .map(|m| crate::not_names::clear(node_id, m))
            .and_then(|m| crate::mentions::kind_of(&m, narrator_id))
            .unwrap_or(Kind::Unclear);
        let list = if kind.is_mention() {
            &mut found.mentioned
        } else {
            &mut found.others
        };
        list.push(NamedIn { node_id, kind });
    }
    Ok(found)
}

/// The narrators criticised with a term (جرح), as (narrator id, saying id) pairs.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn criticised_with(
    conn: &Connection,
    term_id: i64,
) -> rusqlite::Result<Vec<(i64, Option<i64>)>> {
    conn.prepare("SELECT narrator_id, say_id FROM narrator_jarh WHERE term_id = ?1 ORDER BY narrator_id, say_id")?
        .query_map([term_id], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect()
}

/// How many narrators the statistics screen counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
#[schema(as = NarratorTotals)]
pub struct Totals {
    /// Every name in the table (the rows of `RwahAbsName`).
    pub names: i64,
    /// The narrators who report hadiths (`is_narrator` and `has_narrations` set).
    pub reporting: i64,
}

/// The counts of [`Totals`], in one pass over `narrator` (the screen once read 30,087 rows and an id list for them).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn totals(conn: &Connection) -> rusqlite::Result<Totals> {
    conn.query_row(
        "SELECT count(*), count(*) FILTER (WHERE is_narrator = 1 AND has_narrations = 1) FROM narrator",
        [],
        |r| {
            Ok(Totals {
                names: r.get(0)?,
                reporting: r.get(1)?,
            })
        },
    )
}

/// The ids of the narrators (`is_narrator`) who appear in one of `book_ids`, in id order.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn narrators_in_books(conn: &Connection, book_ids: &[i64]) -> rusqlite::Result<Vec<i64>> {
    if book_ids.is_empty() {
        return Ok(Vec::new());
    }
    let marks = vec!["?"; book_ids.len()].join(",");
    let sql = format!(
        "SELECT id FROM narrator WHERE is_narrator = 1 AND id IN
         (SELECT narrator_id FROM narrator_book WHERE book_id IN ({marks})) ORDER BY id"
    );
    conn.prepare(&sql)?
        .query_map(rusqlite::params_from_iter(book_ids.iter()), |r| r.get(0))?
        .collect()
}

/// The service-book texts that give a narrator's biography (node ids).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn biography_nodes(conn: &Connection, narrator_id: i64) -> rusqlite::Result<Vec<i64>> {
    conn.prepare("SELECT service_node_id FROM narrator_biography_source WHERE narrator_id = ?1 ORDER BY service_node_id")?
        .query_map([narrator_id], |r| r.get(0))?
        .collect()
}

/// An entry of a narrator's biography in a book («ترجمته في الكتب»): where it is,
/// cited and opened as a saying's reference is, and its text.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct BiographyEntry {
    /// The entry's node, book, part and page (none for the 2 entries at part 0, page 0); no hadith number, no
    /// passage: the whole node is the entry.
    pub source: crate::criticism::SayRef,
    /// The death year (AH) of the book's author (`book.takhreej_author_death_year`), the entries' order; none where
    /// the data gives 0 (11 books).
    pub author_death_year: Option<i64>,
    pub content: Option<String>,
}

/// A narrator's biography entries in the order of their authors' death, earliest first
/// (`book.takhreej_author_death_year`); entries of the same year by node (the order of the books and of their
/// entries), the books with no year last. A source whose node is missing (3 rows) is left out.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn biography_entries(
    conn: &Connection,
    narrator_id: i64,
) -> rusqlite::Result<Vec<BiographyEntry>> {
    conn.prepare(
        "SELECT n.id, n.book_id, b.title, NULLIF(n.part_num, 0), NULLIF(n.page_num, 0),
                NULLIF(b.takhreej_author_death_year, 0), t(n.content)
         FROM narrator_biography_source s JOIN node n ON n.id = s.service_node_id JOIN book b ON b.id = n.book_id
         WHERE s.narrator_id = ?1
         ORDER BY NULLIF(b.takhreej_author_death_year, 0) IS NULL, b.takhreej_author_death_year, n.id",
    )?
    .query_map([narrator_id], |r| {
        let node_id = r.get(0)?;
        Ok(BiographyEntry {
            source: crate::criticism::SayRef {
                node_id,
                book_id: r.get(1)?,
                book_title: r.get(2)?,
                part: r.get(3)?,
                page: r.get(4)?,
                hadith_number: None,
                link_ids: Vec::new(),
            },
            author_death_year: r.get(5)?,
            content: r
                .get::<_, Option<String>>(6)?
                .map(|c| crate::not_names::clear(node_id, c)),
        })
    })?
    .collect()
}

/// A name form: (id, form text id, text, frequency).
pub type NameForm = (i64, i64, Option<String>, Option<i64>);

/// The name forms of a narrator, one row per form, in id order: (id, form text id, text, frequency).
/// A NULL text stays NULL (not an empty string).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn name_forms(conn: &Connection, narrator_id: i64) -> rusqlite::Result<Vec<NameForm>> {
    conn.prepare("SELECT id, form_text_id, text, frequency FROM narrator_name_form WHERE narrator_id = ?1 ORDER BY id")?
        .query_map([narrator_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
        .collect()
}

/// One way a form is written in the texts (`text_shape`: with a joined «و» or «ل», «والأعمش»), and how often.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct FormShape {
    pub shape: Option<String>,
    pub frequency: i64,
}

/// A form of a narrator's name with all its rows of `narrator_name_form` summed («صور الورود»).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct FormCount {
    /// The form's id (`form_text_id`: one per narrator and text).
    pub form_text_id: i64,
    pub text: Option<String>,
    /// The sum of its rows' frequencies.
    pub frequency: i64,
    /// The written shapes it was summed from, the most frequent first (a tie by the first row).
    pub shapes: Vec<FormShape>,
}

/// A narrator's name forms, one per form with their counts summed, the most frequent first (a tie by the form's id).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn name_forms_summed(conn: &Connection, narrator_id: i64) -> rusqlite::Result<Vec<FormCount>> {
    let mut stmt = conn.prepare(
        "SELECT form_text_id, text, text_shape, COALESCE(frequency, 0) FROM narrator_name_form
         WHERE narrator_id = ?1 ORDER BY form_text_id, id",
    )?;
    let mut rows = stmt.query([narrator_id])?;
    let mut forms: Vec<FormCount> = Vec::new();
    while let Some(r) = rows.next()? {
        let (form, shape): (i64, Option<String>) = (r.get(0)?, r.get(2)?);
        let frequency =
            r.get::<_, i64>(3)? - crate::not_names::miscounted(narrator_id, shape.as_deref());
        if forms.last().is_none_or(|last| last.form_text_id != form) {
            forms.push(FormCount {
                form_text_id: form,
                text: r.get(1)?,
                frequency: 0,
                shapes: Vec::new(),
            });
        }
        let Some(f) = forms.last_mut() else {
            continue;
        };
        f.frequency += frequency;
        match f.shapes.iter_mut().find(|s| s.shape == shape) {
            Some(s) => s.frequency += frequency,
            None => f.shapes.push(FormShape { shape, frequency }),
        }
    }
    for f in &mut forms {
        // stable: a tie keeps the order of the rows
        f.shapes.sort_by_key(|s| std::cmp::Reverse(s.frequency));
    }
    forms.sort_by_key(|f| (std::cmp::Reverse(f.frequency), f.form_text_id));
    Ok(forms)
}

/// The hadiths where a narrator's name has one of his forms («صور الورود»'s «عرض أحاديث»), as node ids, ascending,
/// each once: those whose markup names him (`<راوي ربط="narrator_id" اسم="…">`) in one of the written shapes the form
/// sums (`narrator_name_form.text_shape` of its rows), read from the markup index ([`crate::markup_index::name_form_nodes`]).
/// None for a form that is not his. The form's count is of occurrences: a hadith naming him twice in the form is one
/// hadith here.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn form_hadiths(
    conn: &Connection,
    narrator_id: i64,
    form_text_id: i64,
) -> rusqlite::Result<Vec<i64>> {
    let shapes: Vec<String> = conn
        .prepare_cached(
            "SELECT DISTINCT text_shape FROM narrator_name_form
             WHERE narrator_id = ?1 AND form_text_id = ?2 AND text_shape IS NOT NULL",
        )?
        .query_map([narrator_id, form_text_id], |r| r.get(0))?
        .collect::<Result<_, _>>()?;
    crate::markup_index::name_form_nodes(conn, narrator_id, &shapes)
}

/// The names of narrators, for a list that shows many at once: (id, the short name, or the full name when there is none).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn names_of(conn: &Connection, ids: &[i64]) -> rusqlite::Result<Vec<(i64, Option<String>)>> {
    let mut stmt = conn
        .prepare("SELECT id, COALESCE(NULLIF(short_name, ''), name) FROM narrator WHERE id = ?1")?;
    let mut out = Vec::with_capacity(ids.len());
    for &id in ids {
        if let Some(row) = stmt
            .query_row([id], |r| Ok((r.get(0)?, r.get(1)?)))
            .optional()?
        {
            out.push(row);
        }
    }
    Ok(out)
}

/// A narrator as the list of all of them finds him: by his lineage, by the name he is known by, and by whatever else he is
/// called.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct ListedNarrator {
    pub id: i64,
    /// The full name with the lineage («عامر بن شراحيل ، وقيل : …»).
    pub name: Option<String>,
    /// The name he is known by («الشعبي»); the lineage often does not hold it.
    pub short_name: Option<String>,
    /// What else he is called, each once: his fame name, kunya, laqab and nisbas as the record writes them, then the forms
    /// the texts name him by, the most frequent first («عامر», «عامر الشعبي»; «ابن شهاب» for al-Zuhri).
    pub called: Vec<String>,
    /// The data's stored count (the hadiths whose text names him): which of two namesakes is the likelier one, not
    /// the total of his narrations (`/v1/narrators/{id}`).
    pub hadiths_count: i64,
}

/// A form of a name is his when the texts use it this often, or for this share (one in …) of his occurrences: the markup
/// has slips, a form or two each («عاصم» and «مجالد» once for al-Sha'bi, «أبو هريرة» once for «أبو هرم»).
const FORM_OFTEN: i64 = 3;
const FORM_SHARE: i64 = 10;

/// Every narrator of the table (the rows of `RwahAbsName`, in id order) with all he is found by.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn listed(conn: &Connection) -> rusqlite::Result<Vec<ListedNarrator>> {
    // a narrator's forms, each with its rows' frequencies summed (a few forms each: looked through, not hashed)
    let mut forms: HashMap<i64, Vec<(String, i64)>> = HashMap::new();
    let mut stmt = conn.prepare("SELECT narrator_id, text, frequency FROM narrator_name_form")?;
    let mut rows = stmt.query([])?;
    while let Some(r) = rows.next()? {
        let text = r.get_ref(1)?.as_str_or_null()?.unwrap_or_default();
        let times = r.get::<_, Option<i64>>(2)?.unwrap_or(0);
        let his = forms.entry(r.get(0)?).or_default();
        match his.iter_mut().find(|(known, _)| known == text) {
            Some((_, sum)) => *sum += times,
            None => his.push((text.to_owned(), times)),
        }
    }
    conn.prepare(
        "SELECT id, name, short_name, COALESCE(hadiths_count, 0), fame_name, kunya, laqab, nasab
         FROM narrator ORDER BY id",
    )?
    .query_map([], |r| {
        let id = r.get(0)?;
        let name: Option<String> = r.get(1)?;
        let short_name: Option<String> = r.get(2)?;
        let mut called: Vec<String> = Vec::new();
        let mut add = |text: String| {
            let known = [name.as_deref(), short_name.as_deref()].contains(&Some(text.as_str()));
            if !text.is_empty() && !known && !called.contains(&text) {
                called.push(text);
            }
        };
        for column in 4..8 {
            add(r.get::<_, Option<String>>(column)?.unwrap_or_default());
        }
        let mut his = forms.remove(&id).unwrap_or_default();
        let all: i64 = his.iter().map(|(_, n)| n).sum();
        his.retain(|&(_, n)| n >= FORM_OFTEN || n * FORM_SHARE >= all);
        his.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        for (text, _) in his {
            add(text);
        }
        Ok(ListedNarrator {
            id,
            name,
            short_name,
            called,
            hadiths_count: r.get(3)?,
        })
    })?
    .collect()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    /// Chains, from the Prophet's end: 1 (0 → 7 → 8), 2 (0 → 8 → 7), 3 (7 → 8 → 9); hadith nodes 20, 21, 22, 23,
    /// node 24 missing.
    fn chains() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        crate::schema::Schema::load().create(&conn).unwrap();
        // rows of a few tables only: the books the nodes are of are not there
        conn.execute_batch(
            "PRAGMA foreign_keys = OFF;
             INSERT INTO isnad_narrator (isnad_id, pos, narrator_id) VALUES
               (1, 1, 0), (1, 2, 7), (1, 3, 8), (2, 1, 0), (2, 2, 8), (2, 3, 7), (3, 1, 7), (3, 2, 8), (3, 3, 9);
             INSERT INTO hadith_isnad (hadith_id, isnad_id, isnad_kind, tahdith_chain_id) VALUES
               (22, 1, 1, 0), (20, 1, 1, 0), (20, 3, 2, 0), (21, 2, 1, 0), (23, 3, 1, 0), (24, 1, 1, 0);
             INSERT INTO node (id, book_id, parent_id, sibling_ord) VALUES
               (20, 1, 0, 1), (21, 1, 0, 2), (22, 2, 0, 1), (23, 2, 0, 2);",
        )
        .unwrap();
        conn
    }

    #[test]
    fn the_list_has_all_a_narrator_is_called_but_the_slips_of_the_markup() {
        let conn = Connection::open_in_memory().unwrap();
        crate::schema::Schema::load().create(&conn).unwrap();
        conn.execute_batch(
            "PRAGMA foreign_keys = OFF;
             INSERT INTO narrator (id, name, short_name, kunya, nasab, laqab, hadiths_count) VALUES
               (2, 'عامر بن شراحيل', 'الشعبي', 'أبو عمرو', 'الشعبي ، الكوفي', '', 7834),
               (1, 'غير الشعبي', 'غير الشعبي', NULL, NULL, NULL, NULL);
             INSERT INTO narrator_name_form (id, narrator_id, text, frequency) VALUES
               (1, 2, 'الشعبي', 6000), (2, 2, 'عامر الشعبي', 200), (3, 2, 'عامر', 700), (4, 2, 'عامر', 686),
               (5, 2, 'عاصم', 1), (6, 1, 'رجل', 1);",
        )
        .unwrap();
        let all = listed(&conn).unwrap();
        assert_eq!(all.iter().map(|n| n.id).collect::<Vec<_>>(), [1, 2]);
        // his own names are not said twice; the most frequent form first, its rows summed; «عاصم» is a slip
        assert_eq!(
            all[1].called,
            ["أبو عمرو", "الشعبي ، الكوفي", "عامر", "عامر الشعبي"]
        );
        assert_eq!(all[1].hadiths_count, 7834);
        // a form seen once is his when it is all he has
        assert_eq!(all[0].called, ["رجل"]);
        assert_eq!(all[0].hadiths_count, 0);
    }

    #[test]
    fn a_student_narrates_from_the_teacher_right_before_him() {
        let conn = chains();
        // 8 from 7 in chains 1 and 3: hadith 20 (both chains) once, 22, 23, ascending; 24 is no node
        assert_eq!(hadiths_from(&conn, 8, 7).unwrap(), [20, 22, 23]);
        // 7 from 8 in chain 2 only: the order of the chain matters
        assert_eq!(hadiths_from(&conn, 7, 8).unwrap(), [21]);
        // 9 from 8 (chain 3), not from 7 two places before him
        assert_eq!(hadiths_from(&conn, 9, 8).unwrap(), [20, 23]);
        assert!(hadiths_from(&conn, 9, 7).unwrap().is_empty());
        assert!(hadiths_from(&conn, 99, 7).unwrap().is_empty());
    }

    #[test]
    fn a_students_forms_from_a_teacher_are_those_of_his_place_in_the_chains() {
        let conn = chains();
        // tahdith chains as the chains 1, 2, 3, each form at the teacher's place (the one after him took with it);
        // hadith 20's two chains give 8 from 7 «حدثنا» (chain 1) and «عن» (chain 3); 9 from 8 has no form in chain 3
        conn.execute_batch(
            "UPDATE hadith_isnad SET tahdith_chain_id = isnad_id;
             INSERT INTO tahdith_form (id, name) VALUES (0, 'غير محدد'), (323, 'حدثنا'), (511, 'عن');
             INSERT INTO tahdith_chain_item (chain_id, pos, narrator_id, form_id) VALUES
               (1, 1, 0, 511), (1, 2, 7, 323), (1, 3, 8, NULL), (2, 1, 0, 511), (2, 2, 8, 0), (2, 3, 7, NULL),
               (3, 1, 7, 511), (3, 2, 8, NULL), (3, 3, 9, NULL);",
        )
        .unwrap();
        let seen = |student, teacher| -> Vec<(Option<i64>, Option<String>, Vec<i64>)> {
            forms_from(&conn, student, teacher)
                .unwrap()
                .into_iter()
                .map(|f| (f.form_id, f.name, f.hadith_ids))
                .collect()
        };
        // 8 from 7: «حدثنا» in chain 1 (20, 22; 24 is no node), «عن» in chain 3 (20, 23): a tie by the form's id
        assert_eq!(
            seen(8, 7),
            [
                (Some(323), Some("حدثنا".to_owned()), vec![20, 22]),
                (Some(511), Some("عن".to_owned()), vec![20, 23])
            ]
        );
        // their union is the hadiths of the pair
        let mut all: Vec<i64> = seen(8, 7).into_iter().flat_map(|f| f.2).collect();
        all.sort_unstable();
        all.dedup();
        assert_eq!(all, hadiths_from(&conn, 8, 7).unwrap());
        // the form 0 by its name; a pair without a form in the chain under none
        assert_eq!(
            seen(7, 8),
            [(Some(0), Some("غير محدد".to_owned()), vec![21])]
        );
        assert_eq!(seen(9, 8), [(None, None, vec![20, 23])]);
        assert!(seen(9, 7).is_empty());
    }

    /// Book 1 is nodes 30-33, book 2 nodes 34-36, all hadith nodes. Chain 1 is 0 → 7 → 8, chain 2 is 0 → 8.
    /// Narrator 8 is named in the texts of 30, 31 and 34; his chains are those of 30, 32 (a hadith that takes the chain
    /// of the one before it: «قال:», his name not in its text) and 35 (twice: two chains). Narrator 9 is named in the
    /// text of 33 only (mentioned in its story) and is in no chain.
    fn chains_and_texts() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        crate::schema::Schema::load().create(&conn).unwrap();
        conn.execute_batch(
            "PRAGMA foreign_keys = OFF;
             INSERT INTO book (id, title) VALUES (1, 'أ'), (2, 'ب');
             INSERT INTO node (id, book_id, parent_id, sibling_ord) VALUES
               (30, 1, 0, 1), (31, 1, 0, 2), (32, 1, 0, 3), (33, 1, 0, 4), (34, 2, 0, 1), (35, 2, 0, 2), (36, 2, 0, 3);
             INSERT INTO hadith (node_id) VALUES (30), (31), (32), (33), (34), (35), (36);
             INSERT INTO isnad_narrator (isnad_id, pos, narrator_id) VALUES (1, 1, 0), (1, 2, 7), (1, 3, 8), (2, 1, 0), (2, 2, 8);
             INSERT INTO hadith_isnad (hadith_id, isnad_id, isnad_kind, tahdith_chain_id) VALUES
               (30, 1, 1, 0), (32, 1, 1, 0), (35, 1, 1, 0), (35, 2, 2, 0), (99, 2, 1, 0);",
        )
        .unwrap();
        let named = |narrator: i64, nodes: &[i64]| {
            conn.execute(
                "INSERT INTO markup_link (tag, in_list, link, nodes) VALUES ('راوي', 0, ?1, ?2)",
                rusqlite::params![narrator, crate::packed::pack_ids(nodes).unwrap()],
            )
            .unwrap();
        };
        named(8, &[30, 31, 34]);
        named(9, &[33]);
        named(0, &[33]);
        // the texts here are plain: t() reads them as they are
        conn.create_scalar_function(
            "t",
            1,
            rusqlite::functions::FunctionFlags::SQLITE_DETERMINISTIC,
            |ctx| ctx.get::<Option<String>>(0),
        )
        .unwrap();
        // 31 mentions 8 in its story, 34 brings another chain with him; 33 has no text
        for (node, text) in [
            (31, "<متن>أن أبا بكر اشترى <راوي ربط=\"8\">بلالا</راوي></متن>"),
            (
                34,
                "<متن>الدين النصيحة</متن> وقال <راوي ربط=\"8\">همام</راوي>، عن <راوي ربط=\"5\">قتادة</راوي>",
            ),
        ] {
            conn.execute(
                "UPDATE node SET content = ?2 WHERE id = ?1",
                rusqlite::params![node, text],
            )
            .unwrap();
        }
        conn
    }

    #[test]
    fn his_hadiths_are_those_of_his_chains_and_a_mention_in_the_text_is_apart() {
        let conn = chains_and_texts();
        // the chains give 30, 32 (chain only) and 35 (once for two chains); 99 has a chain and no hadith row
        assert_eq!(chain_hadiths(&conn, 8).unwrap(), [30, 32, 35]);
        assert_eq!(chain_hadith_count(&conn, 8).unwrap(), 3);
        assert_eq!(
            chain_books(&conn, 8).unwrap(),
            [(1, Some("أ".to_owned()), 2), (2, Some("ب".to_owned()), 1)]
        );
        assert_eq!(chain_hadiths_in_book(&conn, 8, 1).unwrap(), [30, 32]);
        assert_eq!(chain_hadiths_in_book(&conn, 8, 2).unwrap(), [35]);
        assert!(chain_hadiths_in_book(&conn, 8, 3).unwrap().is_empty());
        // named in 30 (also his chain's), 31 and 34 (text only): the text-only ones apart, a mention from a chain
        let named = |id| {
            let m = mentions(&conn, id).unwrap();
            let rows = |v: Vec<NamedIn>| v.iter().map(|n| (n.node_id, n.kind)).collect::<Vec<_>>();
            (rows(m.mentioned), rows(m.others))
        };
        assert_eq!(
            named(8),
            (vec![(31, Kind::Mentioned)], vec![(34, Kind::OtherChain)])
        );
        // text only: no hadith of his own, one mention
        assert!(chain_hadiths(&conn, 9).unwrap().is_empty());
        assert_eq!(chain_hadith_count(&conn, 9).unwrap(), 0);
        assert!(chain_books(&conn, 9).unwrap().is_empty());
        assert_eq!(named(9), (vec![(33, Kind::Unclear)], vec![]));
        // the record of an unknown man is named there too, and is no man
        assert_eq!(named(0), (vec![], vec![]));
        // chain only: 7 is in chain 1 and named in no text
        assert_eq!(chain_hadiths(&conn, 7).unwrap(), [30, 32, 35]);
        assert_eq!(named(7), (vec![], vec![]));
        // no such narrator
        assert_eq!(chain_hadith_count(&conn, 99).unwrap(), 0);
        assert_eq!(named(99), (vec![], vec![]));
    }

    #[test]
    fn biography_entries_come_by_their_authors_death_with_part_and_page() {
        let conn = Connection::open_in_memory().unwrap();
        crate::schema::Schema::load().create(&conn).unwrap();
        // the texts here are plain: t() reads them as they are
        conn.create_scalar_function(
            "t",
            1,
            rusqlite::functions::FunctionFlags::SQLITE_DETERMINISTIC,
            |ctx| ctx.get::<Option<String>>(0),
        )
        .unwrap();
        // books by their authors' death: 1 in 852, 2 in 327, 3 with no year (0), 4 in 852 too
        conn.execute_batch(
            "PRAGMA foreign_keys = OFF;
             INSERT INTO book (id, title, takhreej_author_death_year) VALUES
               (1, 'تهذيب التهذيب', 852), (2, 'الجرح والتعديل', 327), (3, 'بلا سنة', 0), (4, 'لسان الميزان', 852);
             INSERT INTO node (id, book_id, parent_id, sibling_ord, content, part_num, page_num) VALUES
               (10, 1, 0, 1, 'نص ١٠', 2, 109), (20, 2, 0, 1, 'نص ٢٠', 4, 146), (30, 3, 0, 1, 'نص ٣٠', 0, 0),
               (40, 4, 0, 1, 'نص ٤٠', 9, 318);
             INSERT INTO narrator_biography_source (narrator_id, service_node_id) VALUES
               (5, 40), (5, 30), (5, 10), (5, 20), (5, 99), (6, 10);",
        )
        .unwrap();
        let entries = biography_entries(&conn, 5).unwrap();
        // (node, part, page, the author's death)
        type Seen = (i64, Option<i64>, Option<i64>, Option<i64>);
        let seen: Vec<Seen> = entries
            .iter()
            .map(|e| {
                (
                    e.source.node_id,
                    e.source.part,
                    e.source.page,
                    e.author_death_year,
                )
            })
            .collect();
        // the earliest author first, the same year by node, no year last; part and page 0 are none; node 99 is
        // missing and left out
        assert_eq!(
            seen,
            [
                (20, Some(4), Some(146), Some(327)),
                (10, Some(2), Some(109), Some(852)),
                (40, Some(9), Some(318), Some(852)),
                (30, None, None, None),
            ]
        );
        let first = &entries[0];
        assert_eq!(first.source.book_id, 2);
        assert_eq!(first.source.book_title.as_deref(), Some("الجرح والتعديل"));
        assert_eq!(first.content.as_deref(), Some("نص ٢٠"));
        assert!(first.source.link_ids.is_empty() && first.source.hadith_number.is_none());
        assert!(biography_entries(&conn, 7).unwrap().is_empty());
    }

    #[test]
    fn name_forms_are_summed_by_form_the_most_frequent_first() {
        let conn = Connection::open_in_memory().unwrap();
        crate::schema::Schema::load().create(&conn).unwrap();
        // al-A'mash's «الأعمش» in four shapes, «سليمان» in two, «أبو محمد» in three of one each, and a tie with
        // «الأشعث» (1 against 1 is broken by the form's id); another narrator's row apart
        conn.execute_batch(
            "INSERT INTO narrator_name_form (id, narrator_id, text, text_shape, frequency, form_text_id) VALUES
               (1, 5, 'أبو محمد', 'أبا محمد', 1, 9), (2, 5, 'أبو محمد', 'أبو محمد', 1, 9),
               (3, 5, 'أبو محمد', 'أبي محمد', 1, 9), (4, 5, 'الأشعث', 'الأشعث', 1, 10),
               (5, 5, 'الأعمش', 'الأعمش', 10537, 11), (6, 5, 'الأعمش', 'الأعمش ح', 1, 11),
               (7, 5, 'الأعمش', 'للأعمش', 7, 11), (8, 5, 'الأعمش', 'والأعمش', 173, 11),
               (9, 5, 'سليمان', 'سليمان', 521, 12), (10, 5, 'سليمان', 'وسليمان', 41, 12),
               (11, 5, 'الأعمش', 'الأعمش', 99, 8), (12, 6, 'الأعمش', 'الأعمش', 3, 20);",
        )
        .unwrap();
        let forms = name_forms_summed(&conn, 5).unwrap();
        let seen: Vec<(i64, &str, i64)> = forms
            .iter()
            .map(|f| (f.form_text_id, f.text.as_deref().unwrap(), f.frequency))
            .collect();
        assert_eq!(
            seen,
            [
                (11, "الأعمش", 10_718),
                (12, "سليمان", 562),
                (8, "الأعمش", 99),
                (9, "أبو محمد", 3),
                (10, "الأشعث", 1),
            ]
        );
        let shapes: Vec<(&str, i64)> = forms[0]
            .shapes
            .iter()
            .map(|s| (s.shape.as_deref().unwrap(), s.frequency))
            .collect();
        assert_eq!(
            shapes,
            [
                ("الأعمش", 10_537),
                ("والأعمش", 173),
                ("للأعمش", 7),
                ("الأعمش ح", 1)
            ]
        );
        // a tie of shapes keeps the rows' order
        assert_eq!(forms[3].shapes[0].shape.as_deref(), Some("أبا محمد"));
        assert!(name_forms_summed(&conn, 7).unwrap().is_empty());
    }

    #[test]
    fn a_forms_hadiths_are_read_from_the_markup_index_with_no_text_to_scan() {
        let conn = Connection::open_in_memory().unwrap();
        crate::schema::Schema::load().create(&conn).unwrap();
        // no node and no text: the hadiths can only come from markup_link's rows of the forms
        conn.execute_batch(
            "INSERT INTO narrator_name_form (id, narrator_id, text, text_shape, frequency, form_text_id) VALUES
               (5, 5, 'الأعمش', 'الأعمش', 3, 11), (6, 5, 'الأعمش', 'الأعمش ح', 1, 11),
               (8, 5, 'الأعمش', 'والأعمش', 2, 11), (9, 5, 'سليمان', 'سليمان', 1, 12),
               (4, 5, 'الأشعث', 'الأشعث', 1, 10), (12, 6, 'الأعمش', 'الأعمش', 1, 20);",
        )
        .unwrap();
        for (shape, narrator, nodes) in [
            ("الأعمش", 5, &[30, 31][..]),
            ("والأعمش", 5, &[31, 33]),
            ("الأعمش", 6, &[40]),
            ("سليمان", 5, &[32]),
        ] {
            conn.execute(
                "INSERT INTO markup_link (tag, in_list, link, nodes) VALUES (?1, 0, ?2, ?3)",
                rusqlite::params![
                    crate::markup_index::name_form_tag(shape),
                    narrator,
                    crate::packed::pack_ids(nodes).unwrap()
                ],
            )
            .unwrap();
        }
        // «الأعمش» sums three shapes: 31, named in two of them, once; «الأعمش ح» is in no text
        assert_eq!(form_hadiths(&conn, 5, 11).unwrap(), [30, 31, 33]);
        assert_eq!(form_hadiths(&conn, 5, 12).unwrap(), [32]);
        // the other narrator's «الأعمش» is his own
        assert_eq!(form_hadiths(&conn, 6, 20).unwrap(), [40]);
        // a form in no text, a form that is not his, no such form
        assert!(form_hadiths(&conn, 5, 10).unwrap().is_empty());
        assert!(form_hadiths(&conn, 5, 20).unwrap().is_empty());
        assert!(form_hadiths(&conn, 5, 99).unwrap().is_empty());
    }
}
