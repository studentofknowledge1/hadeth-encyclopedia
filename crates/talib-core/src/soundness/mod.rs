//! What our books say of a hadith's soundness, for the one line under it («هل هو صحيح؟» at 0 clicks): what it rests on,
//! and never a verdict of ours.
//!
//! In order: the text is in صحيح البخاري or صحيح مسلم; its origin is there (a text of its takhreej group **and** of its
//! wording, [`wording`]); a scholar ruled on this very text, in his own words ([`verdict`]); a scholar ruled on another
//! route of it, the same in wording. A wrong word about a hadith is worse than none, so each asks for more than it
//! needs and says nothing when not sure. Where the scholars differ both sides are given, and how many more spoke, and
//! that there is criticism ([`objection`]) among those only counted, when none is shown.
//! Nothing of this is in `content.db`: it is found when asked, a page of results at a time.

mod objection;
mod verdict;
mod wording;

use std::collections::HashSet;

use rusqlite::{Connection, OptionalExtension};

pub use self::objection::{objects, only_objects};
pub use self::verdict::{Stand, Verdict, verdict};
pub use self::wording::Matn;
use crate::criticism::SayRef;
use crate::judgments::judgments_by_scholar;

const BUKHARI: i64 = 1;
const MUSLIM: i64 = 2;
/// The first hadith of صحيح مسلم after its introduction, by its printed number: what is in the introduction is not of
/// the صحيح by its author's own condition.
const MUSLIM_FIRST: i64 = 8;
/// The most rulings on other routes given (the first few are shown, the rest on a click).
const MOST_ROUTE_RULINGS: usize = 12;

/// What our books say of a hadith's soundness. All empty: they say nothing.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, utoipa::ToSchema)]
pub struct Soundness {
    /// the hadith
    pub id: i64,
    /// it is a hadith of صحيح البخاري or صحيح مسلم, with its compiler's chain (not one he only mentions, nor one of the
    /// introduction of صحيح مسلم)
    pub in_sahih: bool,
    /// the hadith of صحيح البخاري and of صحيح مسلم (the other one, for a text of one of them) that has this text: at most
    /// one of each, the nearest in wording
    pub origins: Vec<Origin>,
    /// the scholars' rulings to show, in their words: on this very text, or, where none spoke of it, on another `route`
    /// (then `route` is set on each). One, and the first for and the first against when they differ
    pub rulings: Vec<Ruling>,
    /// how many judgments on this very text are not among `rulings` (`GET /v1/hadith/{id}/judgments/by-scholar` has all)
    pub others: usize,
    /// who said them, when one scholar said them all
    pub others_by: Option<String>,
    /// the text whose judgments have words of criticism while no ruling against is among `rulings`: this one, or the
    /// `route` whose ruling is given. A caution and not a ruling: it may be of a narrator or of one route
    pub objection: Option<SayRef>,
    /// every one of the `others` is criticism and has no word in favour
    pub others_all_object: bool,
    /// more rulings on other routes
    pub more: Vec<Ruling>,
}

/// The text of صحيح البخاري or صحيح مسلم that a hadith comes from.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct Origin {
    pub place: SayRef,
    /// it has every word of this text; else nearly all (a word more or another here may be what the scholars spoke of)
    pub whole: bool,
}

/// A scholar's ruling, in his words as our books have them.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct Ruling {
    pub scholar_name: String,
    /// the narrator he is, for his card
    pub scholar_id: Option<i64>,
    /// whole, never shortened: «إسناده صحيح» is not «صحيح»
    pub text: String,
    /// where he says it: a book's passage, or the hadith's own book, after its text
    pub source: SayRef,
    /// the other text he ruled on, when it is not this one
    pub route: Option<SayRef>,
}

/// A ruling with what its choice needs.
struct Candidate {
    ruling: Ruling,
    verdict: Verdict,
    /// said by the compiler after the text itself
    own: bool,
}

/// The judgments on a hadith.
struct Said {
    count: usize,
    candidates: Vec<Candidate>,
    /// the scholars, each once
    names: Vec<String>,
    /// one that is not among the candidates has words of criticism
    objected: bool,
    /// how many are criticism with no word in favour, among those that are not candidates
    only_objections: usize,
}

/// A text of a hadith book, read.
struct Text {
    place: SayRef,
    content: String,
}

/// What our books say of the soundness of some hadiths, in the order asked: a heading, a service book's text or an
/// unknown id is left out.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn soundness(conn: &Connection, ids: &[i64]) -> rusqlite::Result<Vec<Soundness>> {
    let mut out = Vec::with_capacity(ids.len());
    for &id in ids {
        if let Some(text) = text_of(conn, id)? {
            out.push(of_text(conn, &text)?);
        }
    }
    Ok(out)
}

fn of_text(conn: &Connection, text: &Text) -> rusqlite::Result<Soundness> {
    let id = text.place.node_id;
    let mut found = Soundness {
        id,
        in_sahih: is_of_the_sahih(text),
        ..Soundness::default()
    };
    let matn = Matn::read(&text.content);
    let siblings = if matn.is_empty() {
        Vec::new()
    } else {
        siblings(conn, id)?
    };
    for book in [BUKHARI, MUSLIM] {
        if book != text.place.book_id {
            found.origins.extend(origin(conn, &matn, book, &siblings)?);
        }
    }
    let said = rulings_on(conn, id, &matn, None)?;
    if said.objected && !is_against(&said.candidates) {
        found.objection = Some(text.place.clone());
    }
    found.rulings = chosen(said.candidates).0;
    found.others = said.count - found.rulings.len();
    found.others_all_object = found.others > 0 && said.only_objections == found.others;
    if let [one] = said.names.as_slice()
        && found.others > 0
    {
        found.others_by = Some(one.clone());
    }
    // another route's only where nobody spoke of this one: «هذا خطأ» on this and «صحيح» on that would mislead
    if said.count == 0 && found.origins.is_empty() && !found.in_sahih {
        (found.rulings, found.more, found.objection) = rulings_on_routes(conn, &matn, &siblings)?;
    }
    Ok(found)
}

/// Whether a text is a hadith its compiler relates in the صحيح: numbered, with his own teacher at the head of the chain, which
/// a text only mentioned («وقال الليث …») has not.
fn is_of_the_sahih(text: &Text) -> bool {
    let from_his_teacher = || text.content.contains("نوع=\"شيخ_المصنف\"");
    let number = text.place.hadith_number.as_deref().unwrap_or("");
    let digits: String = number.chars().take_while(char::is_ascii_digit).collect();
    let first = match text.place.book_id {
        BUKHARI => 1,
        MUSLIM => MUSLIM_FIRST,
        _ => return false,
    };
    digits.parse::<i64>().is_ok_and(|n| n >= first) && from_his_teacher()
}

/// The text of a hadith, with its place; none for a heading or another book's node.
fn text_of(conn: &Connection, id: i64) -> rusqlite::Result<Option<Text>> {
    conn.prepare_cached(
        "SELECT n.id, n.book_id, b.title, n.part_num, n.page_num, h.numbering_print1, NULL, t(n.content)
         FROM hadith h JOIN node n ON n.id = h.node_id LEFT JOIN book b ON b.id = n.book_id
         WHERE h.node_id = ?1 AND n.is_paragraph = 1",
    )?
    .query_row([id], |r| {
        Ok(Text {
            place: SayRef::read(r, 0)?,
            content: r.get::<_, Option<String>>(7)?.unwrap_or_default(),
        })
    })
    .optional()
}

/// A text of the same takhreej groups.
struct Sibling {
    id: i64,
    book_id: i64,
    judged: bool,
}

fn siblings(conn: &Connection, id: i64) -> rusqlite::Result<Vec<Sibling>> {
    conn.prepare_cached(
        "SELECT o.hadith_id, n.book_id, EXISTS(SELECT 1 FROM judgment_hadith j WHERE j.hadith_id = o.hadith_id)
         FROM (SELECT DISTINCT b.hadith_id FROM takhreej a JOIN takhreej b ON b.group_id = a.group_id
               WHERE a.hadith_id = ?1 AND a.group_id > 0) o
         JOIN node n ON n.id = o.hadith_id WHERE o.hadith_id <> ?1 ORDER BY o.hadith_id",
    )?
    .query_map([id], |r| {
        Ok(Sibling {
            id: r.get(0)?,
            book_id: r.get::<_, Option<i64>>(1)?.unwrap_or(0),
            judged: r.get(2)?,
        })
    })?
    .collect()
}

/// The hadith of a صحيح that has this text: of those of its groups that do, the one nearest in length.
fn origin(
    conn: &Connection,
    matn: &Matn,
    book: i64,
    siblings: &[Sibling],
) -> rusqlite::Result<Option<Origin>> {
    let mut best: Option<(f64, Origin)> = None;
    for s in siblings.iter().filter(|s| s.book_id == book) {
        let Some(text) = text_of(conn, s.id)? else {
            continue;
        };
        let other = Matn::read(&text.content);
        let near = other.shared(matn);
        if best.as_ref().is_none_or(|(b, _)| near > *b)
            && is_of_the_sahih(&text)
            && let Some(whole) = matn.found_in(&other)
        {
            let place = text.place;
            best = Some((near, Origin { place, whole }));
        }
    }
    Ok(best.map(|(_, origin)| origin))
}

/// Whether one of the verdicts is against: then one is shown ([`chosen`]), and no caution is needed.
fn is_against(candidates: &[Candidate]) -> bool {
    candidates.iter().any(|c| c.verdict.stand == Stand::Against)
}

/// The judgments on a hadith, and those of them that are verdicts on this text.
fn rulings_on(
    conn: &Connection,
    id: i64,
    matn: &Matn,
    route: Option<&SayRef>,
) -> rusqlite::Result<Said> {
    let mut said = Said {
        count: 0,
        candidates: Vec::new(),
        names: Vec::new(),
        objected: false,
        only_objections: 0,
    };
    for group in judgments_by_scholar(conn, id)? {
        said.count += group.judgments.len();
        let name = group.scholar_name;
        let scholar_id = group.scholar_id;
        for j in group.judgments {
            let own = j.refs.iter().any(|r| r.node_id == id);
            let Some(text) = j.text else { continue };
            let ruling = match (&name, verdict(&text, own)) {
                (Some(name), Some(verdict)) => source(conn, id, j.refs, own, matn, &text)?
                    .map(|source| (name, verdict, source)),
                _ => None,
            };
            let Some((name, verdict, source)) = ruling else {
                said.objected = said.objected || objects(&text);
                said.only_objections += usize::from(only_objects(&text));
                continue;
            };
            said.candidates.push(Candidate {
                ruling: Ruling {
                    scholar_name: name.clone(),
                    scholar_id,
                    text: words_of_his(&text),
                    source,
                    route: route.cloned(),
                },
                verdict,
                own,
            });
        }
        said.names.extend(name);
    }
    Ok(said)
}

/// Where a scholar's ruling is read beside the text it is of: after his own hadith, or by its words in another's book.
fn source(
    conn: &Connection,
    id: i64,
    refs: Vec<SayRef>,
    own: bool,
    matn: &Matn,
    said: &str,
) -> rusqlite::Result<Option<SayRef>> {
    for r in refs {
        if r.node_id == id || (!own && quotes(conn, &r, matn, said)?) {
            return Ok(Some(r));
        }
    }
    Ok(None)
}

/// Whether the passage of a book that rules on a hadith stands beside its words, and has the ruling as given.
fn quotes(conn: &Connection, passage: &SayRef, matn: &Matn, said: &str) -> rusqlite::Result<bool> {
    let content: Option<String> = conn
        .prepare_cached("SELECT t(content) FROM node WHERE id = ?1")?
        .query_row([passage.node_id], |r| r.get(0))?;
    Ok(content.is_some_and(|c| matn.is_quoted_near(&c, &passage.link_ids, said)))
}

/// The rulings on the other texts of the groups that are this one in wording, a ruling on several of them once: those to
/// show, the rest, and the first of these texts with criticism that is not shown, when none against is.
fn rulings_on_routes(
    conn: &Connection,
    matn: &Matn,
    siblings: &[Sibling],
) -> rusqlite::Result<(Vec<Ruling>, Vec<Ruling>, Option<SayRef>)> {
    let mut objection = None;
    let mut all: Vec<Candidate> = Vec::new();
    let mut told: HashSet<(String, String)> = HashSet::new();
    for s in siblings.iter().filter(|s| s.judged) {
        let Some(text) = text_of(conn, s.id)? else {
            continue;
        };
        let other = Matn::read(&text.content);
        if !matn.is_same(&other) {
            continue;
        }
        let said = rulings_on(conn, s.id, &other, Some(&text.place))?;
        if said.objected && objection.is_none() {
            objection = Some(text.place);
        }
        for c in said.candidates {
            if told.insert((c.ruling.scholar_name.clone(), c.ruling.text.clone())) {
                all.push(c);
            }
        }
    }
    // with no ruling to show there is no line, and nothing to be cautious of
    if all.is_empty() || is_against(&all) {
        objection = None;
    }
    let (shown, mut more) = chosen(all);
    more.truncate(MOST_ROUTE_RULINGS);
    Ok((shown, more, objection))
}

/// The rulings to show, and the rest. First what the compiler said after the text itself, then a ruling on the hadith
/// before one on its chain, then the panel's order; with it the first for and the first against, when it is not that
/// one: a favourable ruling is never shown as if no other were there.
fn chosen(mut all: Vec<Candidate>) -> (Vec<Ruling>, Vec<Ruling>) {
    all.sort_by_key(|c| (!c.own, c.verdict.on_chain));
    let first_of = |stand| all.iter().position(|c| c.verdict.stand == stand);
    let mut shown: Vec<usize> = Vec::new();
    for at in [
        (!all.is_empty()).then_some(0),
        first_of(Stand::For),
        first_of(Stand::Against),
    ]
    .into_iter()
    .flatten()
    {
        if !shown.contains(&at) {
            shown.push(at);
        }
    }
    let (mut now, mut later) = (Vec::new(), Vec::new());
    for (i, c) in all.into_iter().enumerate() {
        if shown.contains(&i) {
            now.push(c.ruling);
        } else {
            later.push(c.ruling);
        }
    }
    (now, later)
}

/// A judgment's words without the spaces and the full stop or comma around them.
fn words_of_his(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim_matches([' ', '.', '،', ',', ':', '؛'])
        .to_owned()
}
