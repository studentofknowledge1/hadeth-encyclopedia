//! Criticism of narrators (أقوال أهل العلم في أحوال الرواة): the critics (scholars
//! as critics, with the narrator who transmits their sayings), the sayings about a narrator, and the link between them.
//!
//! A saying is one row of `critic_say`, and its critics are rows of `critic_say_critic`; `say_rows` joins them, one row
//! per critic of a saying.

use std::collections::HashMap;

use rusqlite::{Connection, OptionalExtension};

use crate::unnamed_critics::{self, Inferred, Speaker, UNNAMED};

/// A critic: a scholar, with the narrator who transmits his sayings.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct Critic {
    pub id: i64,
    pub scholar_id: Option<i64>,
    pub relater_id: Option<i64>,
    pub scholar_name: Option<String>,
    pub relater_name: Option<String>,
}

/// One saying of a narrator as seen from one critic.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct SayRow {
    pub say_id: i64,
    pub narrator_id: Option<i64>,
    pub critic_id: i64,
    /// The critic's name (the scholar), so that a list of sayings needs no call per critic.
    pub critic_name: Option<String>,
    /// The narrator the critic is, for his card (a few critics have no record there).
    pub scholar_id: Option<i64>,
    pub text: Option<String>,
    pub sort: Option<i64>,
    /// Where the saying is quoted, one per node (see [`SayRef`]): the scholars' screen shows it under the saying.
    pub refs: Vec<SayRef>,
}

fn critic_from(r: &rusqlite::Row<'_>) -> rusqlite::Result<Critic> {
    Ok(Critic {
        id: r.get(0)?,
        scholar_id: r.get(1)?,
        relater_id: r.get(2)?,
        scholar_name: r.get(3)?,
        relater_name: r.get(4)?,
    })
}

/// Every critic, in id order.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn all_critics(conn: &Connection) -> rusqlite::Result<Vec<Critic>> {
    conn.prepare(
        "SELECT id, scholar_id, relater_id, scholar_name, relater_name FROM critic ORDER BY id",
    )?
    .query_map([], critic_from)?
    .collect()
}

/// The sayings of a narrator as seen from each critic, one row per (saying, critic), in saying order, each with where
/// it is quoted.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn say_rows(
    conn: &Connection,
    sql_where: &str,
    params: &[i64],
) -> rusqlite::Result<Vec<SayRow>> {
    let mut refs: HashMap<i64, Vec<SayRef>> = HashMap::new();
    let mut stmt = conn.prepare(&format!(
        "SELECT s.id, x.service_node_id, n.book_id, b.title, n.part_num, n.page_num, h.numbering_print1, x.link_id
         FROM critic_say s JOIN critic_say_source x ON x.say_id = s.id JOIN node n ON n.id = x.service_node_id
         LEFT JOIN book b ON b.id = n.book_id LEFT JOIN hadith h ON h.node_id = n.id
         WHERE {sql_where} ORDER BY s.id, n.book_id, x.service_node_id, x.link_id"
    ))?;
    for row in stmt.query_map(rusqlite::params_from_iter(params.iter()), |r| {
        Ok((r.get::<_, i64>(0)?, SayRef::read(r, 1)?))
    })? {
        let (say, r) = row?;
        add_ref(refs.entry(say).or_default(), r);
    }
    let sql = format!(
        "SELECT s.id, s.narrator_id, c.critic_id, k.scholar_name, t(s.text), s.sort, k.scholar_id
         FROM critic_say s JOIN critic_say_critic c ON c.say_id = s.id LEFT JOIN critic k ON k.id = c.critic_id
         WHERE {sql_where} ORDER BY s.id, c.critic_id"
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(rusqlite::params_from_iter(params.iter()), |r| {
        Ok(SayRow {
            say_id: r.get(0)?,
            narrator_id: r.get(1)?,
            critic_id: r.get(2)?,
            critic_name: r.get(3)?,
            text: r.get(4)?,
            sort: r.get(5)?,
            scholar_id: r.get(6)?,
            refs: Vec::new(),
        })
    })?;
    rows.map(|row| {
        row.map(|mut said| {
            said.refs = refs.get(&said.say_id).cloned().unwrap_or_default();
            said
        })
    })
    .collect()
}

/// The sayings of a narrator, from every critic.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn sayings_of_narrator(conn: &Connection, narrator_id: i64) -> rusqlite::Result<Vec<SayRow>> {
    say_rows(conn, "s.narrator_id = ?1", &[narrator_id])
}

/// The sayings with the given ids, from every critic.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn sayings_by_id(conn: &Connection, say_ids: &[i64]) -> rusqlite::Result<Vec<SayRow>> {
    if say_ids.is_empty() {
        return Ok(Vec::new());
    }
    let marks = vec!["?"; say_ids.len()].join(",");
    say_rows(conn, &format!("s.id IN ({marks})"), say_ids)
}

/// Where a saying is quoted (`critic_say_source`; for a judgment on a hadith, `judgment_source`): a text node
/// of a book, at a part and page, and the saying's passages in it. A click opens the node with the passage marked.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct SayRef {
    /// The text node that holds the saying (a book's entry, or a hadith of a hadith book).
    pub node_id: i64,
    pub book_id: i64,
    pub book_title: Option<String>,
    /// The node's part and page; none on the one node without them.
    pub part: Option<i64>,
    pub page: Option<i64>,
    /// The hadith's printed number (`hadith.numbering_print1`, «برقم») when the node is a hadith.
    pub hadith_number: Option<String>,
    /// The `ربط` of the saying's elements in the node's text (`<نقد ربط="…">`, `<قول …>`, `<رتبة …>`), to mark them;
    /// none when the data gives 0 (6 sayings). Two when the entry says the same words twice.
    pub link_ids: Vec<i64>,
}

impl SayRef {
    /// A reference from the columns of a row from `at` on: the node, its book, the book's title, the node's part and
    /// page, the hadith's `numbering_print1` (trimmed, none when blank) and the passage's `ربط` (none when 0 or null).
    pub(crate) fn read(r: &rusqlite::Row<'_>, at: usize) -> rusqlite::Result<Self> {
        let link: Option<i64> = r.get(at + 6)?;
        Ok(Self {
            node_id: r.get(at)?,
            book_id: r.get::<_, Option<i64>>(at + 1)?.unwrap_or(0),
            book_title: r.get(at + 2)?,
            part: r.get(at + 3)?,
            page: r.get(at + 4)?,
            hadith_number: r
                .get::<_, Option<String>>(at + 5)?
                .map(|n| n.trim().to_owned())
                .filter(|n| !n.is_empty()),
            link_ids: link.filter(|&l| l != 0).into_iter().collect(),
        })
    }
}

/// A text said about a narrator, shown once: the sayings of the same critics whose words are the same (marks,
/// invisible marks, spaces and punctuation aside: [`same_words`]) with all their references, in the order of the
/// first.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct ShownSaying {
    /// The sayings shown as this one, the first's words kept.
    pub say_ids: Vec<i64>,
    pub text: Option<String>,
    /// The kind of the saying (`critic_say.sort`): 1 a verdict, 2 on his hearing, 4 other information; the least of
    /// the sayings.
    pub sort: Option<i64>,
    /// Where it is quoted, one per node, in the sayings' order; none for the 2 sayings whose node is missing.
    pub refs: Vec<SayRef>,
}

/// The sayings of one critic about a narrator (or of several, for a saying the data gives to them together).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct CriticGroup {
    /// Their critic rows, ascending; none for a scholar without one, or when nobody is named.
    pub critic_ids: Vec<i64>,
    /// Their names, in the order of the data; none when nobody can be named («قائل غير معيَّن»).
    pub names: Vec<String>,
    /// The narrator each of `names` is, in their order, for his card; none for a name the program took from a text
    /// (a few critics have no record there).
    pub narrator_ids: Vec<Option<i64>>,
    /// Set when the data names no critic and the program took the name from the source's book or the saying's text
    /// (`unnamed_critics`): the screen marks the name as the program's.
    pub inferred: Option<Inferred>,
    pub sayings: Vec<ShownSaying>,
}

/// The characters [`same_words`] leaves out: the harakat, the dagger alif, tatweel and the Quranic marks; the
/// invisible marks (ZWNJ, ZWJ, LRM, RLM, ALM, the bidi embeddings and isolates, BOM).
fn is_mark(c: char) -> bool {
    matches!(c,
        '\u{064B}'..='\u{065F}' | '\u{0670}' | '\u{0640}' | '\u{06D6}'..='\u{06ED}'
        | '\u{200B}'..='\u{200F}' | '\u{061C}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{FEFF}')
}

/// The punctuation [`same_words`] makes a space: Latin and Arabic comma, semicolon, question mark, full stop, colon,
/// brackets, quotes, guillemets, dashes.
fn is_punctuation(c: char) -> bool {
    c.is_ascii_punctuation()
        || matches!(c, '،' | '؛' | '؟' | '۔' | '٪' | '٫' | '٬' | '«' | '»' | '﴾' | '﴿' | '\u{2010}'..='\u{2027}' | '\u{2030}'..='\u{205E}')
}

/// A saying's words as [`same_words`] compares them (the marks and
/// the invisible marks out, the punctuation a space, runs of spaces one, the ends trimmed).
#[must_use]
pub fn words_of(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars().filter(|&c| !is_mark(c)) {
        let c = if is_punctuation(c) || c.is_whitespace() {
            ' '
        } else {
            c
        };
        if c == ' ' && (out.is_empty() || out.ends_with(' ')) {
            continue;
        }
        out.push(c);
    }
    let kept = out.trim_end().len();
    out.truncate(kept);
    out
}

/// Whether two sayings say the same words ([`words_of`]); an empty text is the same as no other.
#[must_use]
pub fn same_words(a: &str, b: &str) -> bool {
    let a = words_of(a);
    !a.is_empty() && a == words_of(b)
}

/// The references of the sayings of a narrator, by saying, by book id.
fn refs_of_narrator(
    conn: &Connection,
    narrator_id: i64,
) -> rusqlite::Result<HashMap<i64, Vec<SayRef>>> {
    let mut stmt = conn.prepare(
        "SELECT s.say_id, s.service_node_id, n.book_id, b.title, n.part_num, n.page_num, h.numbering_print1, s.link_id
         FROM critic_say cs JOIN critic_say_source s ON s.say_id = cs.id JOIN node n ON n.id = s.service_node_id
         LEFT JOIN book b ON b.id = n.book_id LEFT JOIN hadith h ON h.node_id = n.id
         WHERE cs.narrator_id = ?1 ORDER BY s.say_id, n.book_id, s.service_node_id, s.link_id",
    )?;
    let rows = stmt.query_map([narrator_id], |r| {
        Ok((r.get::<_, i64>(0)?, SayRef::read(r, 1)?))
    })?;
    let mut by: HashMap<i64, Vec<SayRef>> = HashMap::new();
    for row in rows {
        let (say, r) = row?;
        add_ref(by.entry(say).or_default(), r);
    }
    Ok(by)
}

/// Adds a reference to a saying's list: one per node, the links of the same node together.
pub(crate) fn add_ref(refs: &mut Vec<SayRef>, r: SayRef) {
    if let Some(same) = refs.iter_mut().find(|x| x.node_id == r.node_id) {
        for l in r.link_ids {
            if !same.link_ids.contains(&l) {
                same.link_ids.push(l);
            }
        }
    } else {
        refs.push(r);
    }
}

/// One saying of a narrator, read: its critics (id, name, the narrator he is) in their rows' order, the first row's `seq`.
struct Said {
    say_id: i64,
    text: Option<String>,
    sort: Option<i64>,
    seq: i64,
    critics: Vec<(i64, Option<Name>)>,
}

/// A critic's name, with the narrator he is.
type Name = (String, Option<i64>);

/// Whom a group names: the critic rows, the names, what the program took them from.
type Who = (Vec<i64>, Vec<Name>, Option<Inferred>);

/// A critic's row as a name: none when it has no letters.
fn name_of(name: Option<String>, scholar: Option<i64>) -> Option<Name> {
    name.filter(|n| !n.trim().is_empty()).map(|n| (n, scholar))
}

/// The names of a speaker the data does not name (`unnamed_critics`).
fn speaker_names(conn: &Connection, speaker: Speaker) -> rusqlite::Result<(Vec<i64>, Vec<Name>)> {
    Ok(match speaker {
        Speaker::Critics(ids) => {
            let mut names = Vec::with_capacity(ids.len());
            for &id in ids {
                let named = conn
                    .query_row(
                        "SELECT scholar_name, scholar_id FROM critic WHERE id = ?1",
                        [id],
                        |r| Ok((r.get::<_, Option<String>>(0)?, r.get(1)?)),
                    )
                    .optional()?;
                names.extend(named.and_then(|(name, scholar)| name_of(name, scholar)));
            }
            let mut ids = ids.to_vec();
            ids.sort_unstable();
            (ids, names)
        }
        Speaker::Narrator(id) => {
            let name: Option<String> = conn
                .query_row(
                    "SELECT COALESCE(NULLIF(short_name, ''), name) FROM narrator WHERE id = ?1",
                    [id],
                    |r| r.get(0),
                )
                .optional()?
                .flatten();
            (
                Vec::new(),
                name.map(|n| (n, Some(id))).into_iter().collect(),
            )
        }
        Speaker::Name(name) => (Vec::new(), vec![(name.to_owned(), None)]),
        Speaker::Nobody => (Vec::new(), Vec::new()),
    })
}

/// What the critics said about a narrator, by critic: the critics with a verdict
/// first (the least `critic_say.sort` of their sayings), then by their first row (`critic_say_critic.seq`); a critic's
/// sayings in the order of their rows. A saying the data gives to several critics is shown once, under all of them
/// together. A critic's same words quoted by several books are shown once, with every reference. The 300 sayings
/// whose critic the data does not name go under the speaker the program finds (`unnamed_critics`), marked as such;
/// those of nobody last.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn sayings_by_critic(
    conn: &Connection,
    narrator_id: i64,
) -> rusqlite::Result<Vec<CriticGroup>> {
    NarratorSayings::read(conn, narrator_id)?.by_critic(conn, |_| true)
}

/// A narrator's sayings with their critics and references, read once, to be shown by critic: all of them
/// ([`sayings_by_critic`]) or some (those of a classification, `relations::classifications`).
pub struct NarratorSayings {
    said: Vec<Said>,
    refs: HashMap<i64, Vec<SayRef>>,
}

impl NarratorSayings {
    /// Reads the sayings about a narrator, their critics in their rows' order, and their references.
    ///
    /// # Errors
    /// [`rusqlite::Error`] when reading fails.
    pub fn read(conn: &Connection, narrator_id: i64) -> rusqlite::Result<Self> {
        let refs = refs_of_narrator(conn, narrator_id)?;
        let mut stmt = conn.prepare(
            "SELECT s.id, t(s.text), s.sort, c.critic_id, c.seq, k.scholar_name, k.scholar_id
             FROM critic_say s JOIN critic_say_critic c ON c.say_id = s.id LEFT JOIN critic k ON k.id = c.critic_id
             WHERE s.narrator_id = ?1 ORDER BY c.seq, s.id, c.critic_id",
        )?;
        let mut said: Vec<Said> = Vec::new();
        let mut at: HashMap<i64, usize> = HashMap::new();
        let rows = stmt.query_map([narrator_id], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, Option<String>>(1)?,
                r.get::<_, Option<i64>>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, Option<i64>>(4)?.unwrap_or(i64::MAX),
                name_of(r.get(5)?, r.get(6)?),
            ))
        })?;
        for row in rows {
            let (say_id, text, sort, critic, seq, name) = row?;
            let i = *at.entry(say_id).or_insert_with(|| {
                said.push(Said {
                    say_id,
                    text,
                    sort,
                    seq,
                    critics: Vec::new(),
                });
                said.len() - 1
            });
            let s = &mut said[i];
            if !s.critics.iter().any(|(c, _)| *c == critic) {
                s.critics.push((critic, name));
            }
        }
        Ok(Self { said, refs })
    }

    /// The sayings `keep` takes (by say_id), by critic as [`sayings_by_critic`] shows them all.
    ///
    /// # Errors
    /// [`rusqlite::Error`] when reading a name the program finds fails.
    pub fn by_critic(
        &self,
        conn: &Connection,
        keep: impl Fn(i64) -> bool,
    ) -> rusqlite::Result<Vec<CriticGroup>> {
        group_by_critic(
            conn,
            self.said.iter().filter(|s| keep(s.say_id)),
            &self.refs,
        )
    }
}

/// The sayings by critic in the order of «ترتيب بالتوثيق», each text once (see [`sayings_by_critic`]).
fn group_by_critic<'a>(
    conn: &Connection,
    said: impl Iterator<Item = &'a Said>,
    refs: &HashMap<i64, Vec<SayRef>>,
) -> rusqlite::Result<Vec<CriticGroup>> {
    // the groups, in the order of their first saying; a saying's group is whom it names
    let mut groups: Vec<(Who, Vec<&Said>)> = Vec::new();
    for s in said {
        let named: Vec<&(i64, Option<Name>)> =
            s.critics.iter().filter(|(c, _)| *c != UNNAMED).collect();
        let who: Who = if named.is_empty() {
            let book = refs
                .get(&s.say_id)
                .and_then(|r| r.first())
                .map(|r| r.book_id);
            let (speaker, from) =
                unnamed_critics::speaker(s.say_id, book).unwrap_or((Speaker::Nobody, None));
            let (ids, names) = speaker_names(conn, speaker)?;
            (ids, names, from)
        } else {
            let mut ids: Vec<i64> = named.iter().map(|(c, _)| *c).collect();
            ids.sort_unstable();
            (
                ids,
                named.iter().filter_map(|(_, n)| n.clone()).collect(),
                None,
            )
        };
        let same = |w: &Who| w.0 == who.0 && w.2 == who.2 && (!w.0.is_empty() || w.1 == who.1);
        match groups.iter_mut().find(|(w, _)| same(w)) {
            Some((_, members)) => members.push(s),
            None => groups.push((who, vec![s])),
        }
    }
    // «ترتيب بالتوثيق»: nobody last, then the least kind, then the first row
    let key = |(who, members): &(Who, Vec<&Said>)| {
        let nobody = who.0.is_empty() && who.1.is_empty();
        let sort = members
            .iter()
            .filter_map(|s| s.sort)
            .min()
            .unwrap_or(i64::MAX);
        let seq = members.iter().map(|s| s.seq).min().unwrap_or(i64::MAX);
        (nobody, sort, seq)
    };
    groups.sort_by_key(key);
    Ok(groups
        .into_iter()
        .map(|((critic_ids, names, inferred), members)| {
            let mut shown: Vec<(String, ShownSaying)> = Vec::new();
            for s in members {
                let words = s.text.as_deref().map(words_of).unwrap_or_default();
                let its_refs = refs.get(&s.say_id).cloned().unwrap_or_default();
                if let Some((_, one)) = shown
                    .iter_mut()
                    .find(|(w, _)| !words.is_empty() && *w == words)
                {
                    one.say_ids.push(s.say_id);
                    one.sort = match (one.sort, s.sort) {
                        (Some(a), Some(b)) => Some(a.min(b)),
                        (a, b) => a.or(b),
                    };
                    for r in its_refs {
                        add_ref(&mut one.refs, r);
                    }
                } else {
                    shown.push((
                        words,
                        ShownSaying {
                            say_ids: vec![s.say_id],
                            text: s.text.clone(),
                            sort: s.sort,
                            refs: its_refs,
                        },
                    ));
                }
            }
            let (names, narrator_ids) = names.into_iter().unzip();
            CriticGroup {
                critic_ids,
                names,
                narrator_ids,
                inferred,
                sayings: shown.into_iter().map(|(_, s)| s).collect(),
            }
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saying_comes_with_the_name_of_each_critic() {
        let conn = Connection::open_in_memory().unwrap();
        crate::schema::Schema::load().create(&conn).unwrap();
        crate::content::register_text_function(&conn).unwrap();
        conn.execute_batch(
            "INSERT INTO critic (id, scholar_id, relater_id, scholar_name, relater_name) VALUES (5, 1, 0, 'يحيى بن معين', '');
             INSERT INTO critic_say (id, narrator_id, text, sort) VALUES (1, 3, NULL, 1);
             INSERT INTO critic_say_critic (say_id, critic_id) VALUES (1, 5), (1, 6);",
        )
        .unwrap();
        let rows = sayings_of_narrator(&conn, 3).unwrap();
        let names: Vec<_> = rows
            .iter()
            .map(|r| (r.critic_id, r.critic_name.as_deref()))
            .collect();
        // a critic missing from the table still gives its saying, without a name
        assert_eq!(names, [(5, Some("يحيى بن معين")), (6, None)]);
    }

    /// A content db of sayings with plain texts (`t` the identity): critics 5 (أحمد) and 6 (ابن معين), and Ibn
    /// Hajar's row; books 49 and 51 (Ibn Hajar's), 48 (al-Mizzi's) and 9 (a hadith book).
    /// A saying of narrator 3: (id, text, sort, its critics as (critic, seq), its node, its link).
    type Row<'a> = (i64, &'a str, i64, &'a [(i64, i64)], i64, i64);

    fn sayings_db(sayings: &[Row<'_>]) -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        crate::schema::Schema::load().create(&conn).unwrap();
        conn.create_scalar_function(
            "t",
            1,
            rusqlite::functions::FunctionFlags::SQLITE_UTF8,
            |ctx| ctx.get::<Option<String>>(0),
        )
        .unwrap();
        conn.execute_batch(
            "INSERT INTO critic (id, scholar_id, scholar_name) VALUES (5, 1, 'أحمد'), (6, 2, 'ابن معين'),
               (221280, 3, 'ابن حجر');
             INSERT INTO book (id, title) VALUES (48, 'تهذيب الكمال'), (49, 'تهذيب التهذيب'), (51, 'تقريب التهذيب'),
               (9, 'مسند الدارمي');
             INSERT INTO node (id, book_id, part_num, page_num) VALUES (480, 48, 2, 301), (490, 49, 1, 101),
               (510, 51, 1, 448), (90, 9, 3, 12);
             INSERT INTO hadith (node_id, numbering_print1) VALUES (90, ' 751 ');",
        )
        .unwrap();
        for &(id, text, sort, critics, node, link) in sayings {
            conn.execute(
                "INSERT INTO critic_say (id, narrator_id, text, sort) VALUES (?1, 3, ?2, ?3)",
                rusqlite::params![id, text, sort],
            )
            .unwrap();
            for &(critic, seq) in critics {
                conn.execute(
                    "INSERT INTO critic_say_critic (say_id, critic_id, seq) VALUES (?1, ?2, ?3)",
                    [id, critic, seq],
                )
                .unwrap();
            }
            conn.execute(
                "INSERT INTO critic_say_source (say_id, service_node_id, link_id, is_hadith_node) VALUES (?1, ?2, ?3, 0)",
                [id, node, link],
            )
            .unwrap();
        }
        conn
    }

    #[test]
    fn the_sayings_come_by_critic_verdicts_first_each_text_once_with_its_references() {
        let conn = sayings_db(&[
            (1, "قال ابن معين: كان عالما", 4, &[(6, 1)], 480, 11),
            (2, "وقال أحمد : ثقة .", 1, &[(5, 2)], 480, 12),
            (3, "وقال أحمد: ثقة", 1, &[(5, 7)], 490, 13),
            (
                4,
                "قال أحمد وابن معين: لا بأس به",
                2,
                &[(6, 4), (5, 5)],
                90,
                14,
            ),
            (5, "صدوق", 1, &[(0, 6)], 510, 15),
            (99446, "لا يعرف", 1, &[(0, 3)], 510, 16),
            (7, "ثقة", 1, &[(6, 8)], 999, 17),
        ]);
        let groups = sayings_by_critic(&conn, 3).unwrap();
        let seen: Vec<_> = groups
            .iter()
            .map(|g| {
                (
                    g.names.join("، "),
                    g.inferred,
                    g.sayings
                        .iter()
                        .map(|s| s.say_ids.clone())
                        .collect::<Vec<_>>(),
                )
            })
            .collect();
        assert_eq!(
            seen,
            [
                // verdicts (least kind 1) by their first row: ابن معين (1: his saying of kind 4 is his first row;
                // his verdict, saying 7, gives the kind), أحمد (2), Ibn Hajar's own words (6)
                ("ابن معين".to_owned(), None, vec![vec![1], vec![7]]),
                ("أحمد".to_owned(), None, vec![vec![2, 3]]),
                ("ابن حجر".to_owned(), Some(Inferred::Book), vec![vec![5]]),
                // a saying of both, once, under both in their rows' order
                ("ابن معين، أحمد".to_owned(), None, vec![vec![4]]),
                // nobody named, last
                (String::new(), None, vec![vec![99446]]),
            ]
        );
        // the same words of أحمد in two books: the first's words, both references
        let ahmad = &groups[1].sayings[0];
        assert_eq!(ahmad.text.as_deref(), Some("وقال أحمد : ثقة ."));
        let refs: Vec<_> = ahmad
            .refs
            .iter()
            .map(|r| {
                (
                    r.book_title.as_deref().unwrap(),
                    r.part,
                    r.page,
                    r.node_id,
                    r.link_ids.clone(),
                )
            })
            .collect();
        assert_eq!(
            refs,
            [
                ("تهذيب الكمال", Some(2), Some(301), 480, vec![12]),
                ("تهذيب التهذيب", Some(1), Some(101), 490, vec![13])
            ]
        );
        assert_eq!(groups[1].critic_ids, [5]);
        assert_eq!(groups[2].critic_ids, [221280]);
        assert_eq!(groups[3].critic_ids, [5, 6]);
        // whose card each name has, in the names' order
        assert_eq!(groups[1].narrator_ids, [Some(1)]);
        assert_eq!(groups[3].narrator_ids, [Some(2), Some(1)]);
        assert!(groups[4].narrator_ids.is_empty());
        // a hadith source gives its printed number; a node that does not exist gives no reference
        assert_eq!(
            groups[3].sayings[0].refs[0].hadith_number.as_deref(),
            Some("751")
        );
        assert!(groups[0].sayings[1].refs.is_empty());
    }

    #[test]
    fn the_same_node_twice_is_one_reference_with_both_passages() {
        let conn = sayings_db(&[
            (1, "مقبول", 1, &[(221280, 1)], 510, 21),
            (2, "مقبول", 1, &[(221280, 2)], 510, 22),
            (3, "متروك", 1, &[(221280, 3)], 510, 0),
        ]);
        let groups = sayings_by_critic(&conn, 3).unwrap();
        assert_eq!(groups.len(), 1);
        let s = &groups[0].sayings;
        assert_eq!(s[0].say_ids, [1, 2]);
        assert_eq!(s[0].refs.len(), 1);
        assert_eq!(s[0].refs[0].link_ids, [21, 22]);
        // a link 0 marks nothing
        assert!(s[1].refs[0].link_ids.is_empty());
    }

    #[test]
    fn words_are_the_same_whatever_their_marks_spaces_and_punctuation() {
        assert_eq!(
            words_of("  وقال  الدَّارقطني : متروك . "),
            "وقال الدارقطني متروك"
        );
        assert!(same_words(
            "قال الدارقطني : لا بأس به شيخ مقل .",
            "قال الدارقطني : لا بأس به شيخ مقل"
        ));
        assert!(same_words("\u{200c}«ثقة»", "ثقة"));
        // another word, a leading «و», another letter form: not the same (N3 and beyond stay apart)
        assert!(!same_words("وقال أبو حاتم : ثقة", "قال أبو حاتم : ثقة"));
        assert!(!same_words("ثقة", "ثقه"));
        assert!(!same_words("", ""));
    }
}
