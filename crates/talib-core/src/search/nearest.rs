//! The nearest texts first ([`Combine::Nearest`](crate::search::Combine::Nearest)): the texts with the phrase, then those with all its words, then those
//! with some of them, the rarer words and the more of them first. It is made of the
//! engine's own three combinations ([`crate::search::query`]) over the same index.

use crate::search::index::{MorphIndex, Row, Term, TokenId, intersect_sorted};
use crate::search::lexical::{normalise_query, query_words};
use crate::search::query::{Mode, Search, SearchError, WordHit, typed_tokens, word_hit};

/// How near a text is to the words asked, the nearest first.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, utoipa::ToSchema,
)]
#[schema(as = SearchTierName)]
#[serde(rename_all = "camelCase")]
pub enum Tier {
    /// The words at consecutive positions, in order (a search of one word has this tier alone).
    Phrase,
    /// All the words, anywhere.
    All,
    /// Some of the words.
    Some,
}

/// The place of a row (or of a node) in the nearest search: a smaller rank comes first, rows of one rank in the order
/// of the books.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Rank {
    pub tier: Tier,
    /// In the first two tiers: 0 for the words as spelled, 1 with a spelling forgiven. In the last: less for rarer words
    /// and more of them.
    order: u32,
}

/// How much a word tells of a text: its inverse document frequency (`rows` of `total` hold it), always above 0, so a row
/// with one word that every row has is still found.
#[allow(clippy::cast_precision_loss)]
fn weight(rows: usize, total: usize) -> f32 {
    let (rows, total) = (rows as f32, total as f32);
    (1.0 + ((total - rows).max(0.0) + 0.5) / (rows + 0.5)).ln()
}

/// The words of a query, each once.
fn distinct(words: &[String]) -> Vec<usize> {
    (0..words.len())
        .filter(|&i| !words[..i].contains(&words[i]))
        .collect()
}

/// Rows with all the words, and those of them with the phrase.
type Both = (Vec<Row>, Vec<Row>);

/// Of the rows with all the words and of those with the phrase, those that have them spelled as typed; `None` when no
/// spelling was forgiven.
fn as_spelled<I: MorphIndex>(
    idx: &I,
    mode: Mode,
    (words, hits): (&[String], &[WordHit]),
    (all, phrase): (&[Row], &[Row]),
) -> Result<Option<Both>, SearchError> {
    let typed: Vec<Vec<TokenId>> = words
        .iter()
        .map(|w| typed_tokens(idx, mode, w))
        .collect::<Result<_, _>>()?;
    let mut left = None;
    for (typed, hit) in typed.iter().zip(hits) {
        if *typed != hit.tokens {
            let terms: Vec<Term> = typed.iter().map(|&t| Term::Token(t)).collect();
            let rows = idx.rows_of(&terms)?;
            left = Some(intersect_sorted(left.as_deref().unwrap_or(all), &rows));
        }
    }
    let Some(all) = left else { return Ok(None) };
    let mut phrase = intersect_sorted(phrase, &all);
    if words.len() > 1 {
        let typed: Vec<&[TokenId]> = typed.iter().map(Vec::as_slice).collect();
        phrase = idx.phrase_rows(&phrase, &typed)?;
    }
    Ok(Some((all, phrase)))
}

/// The rows of a search and their ranks, in the order of the ranks then of the rows. `total` is how many rows the index
/// has; `spec.combine` is [`Combine::Nearest`](crate::search::Combine::Nearest).
///
/// # Errors
/// As [`crate::search::query::search`].
pub fn nearest<I: MorphIndex>(
    idx: &I,
    spec: &Search<'_>,
    total: usize,
) -> Result<Vec<(Rank, Row)>, SearchError> {
    let words = query_words(&normalise_query(spec.text));
    if words.is_empty() {
        return Err(SearchError::NoWords);
    }
    let hits: Vec<WordHit> = words
        .iter()
        .map(|w| word_hit(idx, spec, w))
        .collect::<Result<_, _>>()?;
    let once = distinct(&words);
    let mut all = hits[0].rows.clone();
    for &i in once.iter().skip(1) {
        all = intersect_sorted(&all, &hits[i].rows);
    }
    let tokens: Vec<&[TokenId]> = hits.iter().map(|h| h.tokens.as_slice()).collect();
    let phrase = if words.len() == 1 {
        all.clone()
    } else {
        idx.phrase_rows(&all, &tokens)?
    };

    let spelled = if spec.misspell {
        as_spelled(idx, spec.mode, (&words, &hits), (&all, &phrase))?
    } else {
        None
    };
    let (in_all, in_phrase) = spelled.unzip();
    let mut out = Vec::new();
    ranked(Tier::Phrase, &phrase, in_phrase.as_deref(), &mut out);
    let rest: Vec<Row> = all
        .iter()
        .filter(|r| phrase.binary_search(r).is_err())
        .copied()
        .collect();
    ranked(Tier::All, &rest, in_all.as_deref(), &mut out);
    if once.len() > 1 {
        some(
            &once
                .iter()
                .map(|&i| hits[i].rows.as_slice())
                .collect::<Vec<_>>(),
            &all,
            total,
            &mut out,
        );
    }
    out.sort_unstable();
    Ok(out)
}

/// Adds the rows of one of the first two tiers, those as `spelled` (`None`: all of them) before the others.
fn ranked(tier: Tier, rows: &[Row], spelled: Option<&[Row]>, out: &mut Vec<(Rank, Row)>) {
    out.extend(rows.iter().map(|&r| {
        let order = u32::from(spelled.is_some_and(|s| s.binary_search(&r).is_err()));
        (Rank { tier, order }, r)
    }));
}

/// Adds the rows with some of the words (`words`: the rows of each), those of `all` left out.
fn some(words: &[&[Row]], all: &[Row], total: usize, out: &mut Vec<(Rank, Row)>) {
    let end = words
        .iter()
        .filter_map(|r| r.last())
        .max()
        .map_or(0, |&r| r as usize + 1);
    let mut score = vec![0.0_f32; end];
    for rows in words {
        let w = weight(rows.len(), total);
        for &r in *rows {
            score[r as usize] += w;
        }
    }
    for &r in all {
        score[r as usize] = 0.0;
    }
    out.extend(
        score
            .iter()
            .enumerate()
            .filter(|(_, s)| **s > 0.0)
            .map(|(r, s)| {
                // the order of positive floats is that of their bits
                let rank = Rank {
                    tier: Tier::Some,
                    order: u32::MAX - s.to_bits(),
                };
                (rank, u32::try_from(r).unwrap_or(u32::MAX))
            }),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::search::index::MemIndex;
    use crate::search::query::Combine;
    use crate::search::testdata::toy;

    fn run(ix: &MemIndex, mode: Mode, text: &str, misspell: bool) -> Vec<(Tier, Row)> {
        let spec = Search {
            mode,
            text,
            combine: Combine::Nearest,
            misspell,
        };
        nearest(ix, &spec, 5)
            .unwrap()
            .into_iter()
            .map(|(r, row)| (r.tier, row))
            .collect()
    }

    #[test]
    fn the_phrase_comes_first_then_all_the_words_then_some() {
        // rows: 0 "كتب في"; 1 "كاتب في البيت"; 2 "في كتاب"; 3 "كتاب"; 4 "البيت في كتب"
        assert_eq!(
            run(&toy(), Mode::Exact, "في كتب", false),
            [
                (Tier::Phrase, 4),
                (Tier::All, 0),
                (Tier::Some, 1),
                (Tier::Some, 2)
            ]
        );
    }

    #[test]
    fn rarer_words_and_more_of_them_come_first_among_some() {
        // كاتب is in one row, في in four: row 1 has كاتب and في; the rest في alone, in the order of the books
        assert_eq!(
            run(&toy(), Mode::Exact, "كاتب في كتاب", false),
            [
                (Tier::Some, 1),
                (Tier::Some, 2),
                (Tier::Some, 3),
                (Tier::Some, 0),
                (Tier::Some, 4)
            ]
        );
    }

    #[test]
    fn one_word_has_one_tier_and_a_word_repeated_counts_once() {
        assert_eq!(
            run(&toy(), Mode::Root, "كاتب", false),
            [0, 1, 2, 3, 4].map(|r| (Tier::Phrase, r))
        );
        assert_eq!(
            run(&toy(), Mode::Exact, "كتاب كتاب", false),
            [(Tier::All, 2), (Tier::All, 3)]
        );
    }

    #[test]
    fn the_words_as_spelled_come_before_a_spelling_forgiven() {
        let mut ix = toy();
        ix.add_token(5, "ألبيت", vec![]);
        ix.finish();
        // row 1 has «ألبيت» in place of «البيت», row 4 has it as typed
        ix.token_rows.insert(4, vec![4]);
        ix.token_rows.insert(5, vec![1]);
        let rt = ix.row_tokens.get_mut(&1).unwrap();
        rt.token_ids[2] = 5;
        assert_eq!(
            run(&ix, Mode::Exact, "البيت", true),
            [(Tier::Phrase, 4), (Tier::Phrase, 1)]
        );
        assert_eq!(
            run(&ix, Mode::Exact, "البيت في", true),
            [
                (Tier::Phrase, 4),
                (Tier::All, 1),
                (Tier::Some, 0),
                (Tier::Some, 2)
            ]
        );
        assert_eq!(run(&ix, Mode::Exact, "البيت", false), [(Tier::Phrase, 4)]);
    }

    #[test]
    fn a_word_that_every_row_has_still_finds_them() {
        // every row has the root of كتب, none غائب
        assert_eq!(
            run(&toy(), Mode::Root, "كتب غائب", false),
            [0, 1, 2, 3, 4].map(|r| (Tier::Some, r))
        );
    }

    #[test]
    fn a_query_without_words_is_an_error() {
        let spec = Search {
            mode: Mode::Exact,
            text: " + ",
            combine: Combine::Nearest,
            misspell: true,
        };
        assert_eq!(nearest(&toy(), &spec, 5), Err(SearchError::NoWords));
    }
}
