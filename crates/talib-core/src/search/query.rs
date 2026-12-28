//! The engine's four search functions (`exact`, `semiExact`, `stem`, `root`) over a [`MorphIndex`], and how the words
//! of a query combine.

use std::collections::{BTreeSet, HashSet};

use thiserror::Error;

use crate::search::index::{
    Analysis, FEATURE_KEY, FEATURE_SPAN, MorphIndex, PATTERN_KEY, ReadError, Row, Term, TokenId,
    WordPattern, intersect_sorted, union_sorted,
};
use crate::search::lexical::{
    excluded_variants, letters_and_marks, near_variants, normalise_query, query_words,
    wildcard_regex, word_variants,
};

/// The search function (`exact`, `semiExact`, `stem`, `root` in the app's requests).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Deserialize, utoipa::ToSchema)]
#[schema(as = SearchMode)]
#[serde(rename_all = "camelCase")]
pub enum Mode {
    /// Words with the same letters and harakat.
    Exact,
    /// Same root, pattern and affixes.
    SemiExact,
    /// Same root and pattern.
    Stem,
    /// Same root.
    Root,
}

/// How the words of a query combine (`any`, `all`, `phrase` in the app's requests).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Deserialize, utoipa::ToSchema)]
#[schema(as = SearchCombine)]
#[serde(rename_all = "camelCase")]
pub enum Combine {
    /// Rows with at least one of the words (`any(...)`).
    Any,
    /// Rows with all of them, anywhere (`Disordered(...)`).
    All,
    /// The words at consecutive positions, in order (a bare `exact('a b')`).
    Phrase,
    /// The texts with the phrase, then those with all the words, then those with some of them
    /// ([`crate::search::nearest`]). Where a plain set of rows is asked (one more criterion of a
    /// multi search, [`search`]) it means all the words: a criterion narrows.
    Nearest,
}

/// The names of [`Mode`] and [`Combine`] are their serde names, so the CLI reads what the app's requests send.
fn by_name<T: serde::de::DeserializeOwned>(s: &str, what: &str, names: &str) -> Result<T, String> {
    serde_json::from_value(serde_json::Value::String(s.to_owned()))
        .map_err(|_| format!("unknown {what} {s} ({names})"))
}

impl std::str::FromStr for Mode {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        by_name(s, "mode", "exact, semiExact, stem, root")
    }
}

impl std::str::FromStr for Combine {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        by_name(s, "combination", "any, all, phrase, nearest")
    }
}

/// A search on one column.
#[derive(Debug, Clone)]
pub struct Search<'a> {
    /// The function.
    pub mode: Mode,
    /// The query text.
    pub text: &'a str,
    /// How its words combine.
    pub combine: Combine,
    /// Add the engine's spelling variants.
    pub misspell: bool,
}

/// Why a search cannot run.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum SearchError {
    /// The query has no words after trimming.
    #[error("search without words")]
    NoWords,
    /// A wildcard pattern could not be compiled.
    #[error("bad pattern: {0}")]
    Pattern(String),
    /// The index could not be read.
    #[error(transparent)]
    Index(#[from] ReadError),
}

/// Every morphological key of an analysis (its root, its pattern, its affix features): those of the richest mode.
pub(crate) fn all_keys(a: &Analysis) -> Vec<u32> {
    keys_of(Mode::SemiExact, a)
}

fn keys_of(mode: Mode, a: &Analysis) -> Vec<u32> {
    let mut keys = vec![a.root];
    if matches!(mode, Mode::Stem | Mode::SemiExact) && a.mp != 0 {
        keys.push(PATTERN_KEY + a.mp);
    }
    if mode == Mode::SemiExact {
        for (j, &v) in a.feats.iter().enumerate() {
            if v != 0 {
                keys.push(FEATURE_KEY + FEATURE_SPAN * u32::try_from(j).unwrap_or(0) + v);
            }
        }
    }
    keys.sort_unstable();
    keys.dedup();
    keys
}

/// The letters of a pattern before its first wildcard (`?`, `؟` or `*`): every token it matches starts with them.
fn literal_prefix(letters: &str) -> String {
    letters
        .chars()
        .take_while(|&c| c != '*' && c != '?' && c != '\u{061F}')
        .collect()
}

/// The exact tokens of the variants of a word, ascending: a lookup per plain variant, one pass over the dictionary
/// for all the variants with wildcards.
fn exact_tokens<I: MorphIndex>(idx: &I, variants: &[String]) -> Result<Vec<TokenId>, SearchError> {
    let mut out = Vec::new();
    let mut patterns = Vec::new();
    for v in variants {
        let lm = letters_and_marks(v);
        match wildcard_regex(&lm.letters) {
            None => out.extend(idx.exact_tokens(&lm.letters, &lm.mark_keys())),
            Some(rx) => {
                let regex = regex::bytes::Regex::new(&rx)
                    .map_err(|e| SearchError::Pattern(e.to_string()))?;
                // harakat positions shift after '*': not followed
                let marks = if lm.letters.contains('*') {
                    Vec::new()
                } else {
                    lm.mark_keys()
                };
                patterns.push(WordPattern {
                    regex,
                    prefix: literal_prefix(&lm.letters),
                    marks,
                });
            }
        }
    }
    if !patterns.is_empty() {
        out.extend(idx.pattern_tokens(&patterns));
    }
    out.sort_unstable();
    out.dedup();
    Ok(out)
}

/// Tokens of a word for a mode, ascending: its exact tokens, plus for the other modes the tokens of every
/// analysis (the intersection of the token sets of its keys).
fn word_tokens<I: MorphIndex>(
    idx: &I,
    mode: Mode,
    exact: Vec<TokenId>,
    analyses: &[Analysis],
) -> Vec<TokenId> {
    let mut tokens = exact;
    if mode == Mode::Exact {
        return tokens;
    }
    for a in analyses {
        let keys = keys_of(mode, a);
        let mut sets = keys.iter().map(|&k| idx.key_tokens(k));
        let Some(first) = sets.next() else { continue };
        let mut acc = first.into_owned();
        for s in sets {
            acc = intersect_sorted(&acc, &s);
        }
        tokens = union_sorted(tokens, acc);
    }
    tokens
}

/// What one word looks up: its tokens, the terms of its mode, and (for root and stem) the tokens used when
/// those terms give no row.
#[derive(Debug, Clone, PartialEq, Eq)]
struct WordPlan {
    /// Tokens of the word (exact forms and the tokens of its analyses), ascending.
    tokens: Vec<TokenId>,
    /// Terms whose rows are the answer.
    primary: Vec<Term>,
    /// For root and stem: the answer is these tokens' rows when the primary rows are empty.
    fallback: Vec<Term>,
}

fn word_plan<I: MorphIndex>(
    idx: &I,
    mode: Mode,
    variants: &[String],
) -> Result<WordPlan, SearchError> {
    let exact = exact_tokens(idx, variants)?;
    // analyses of every variant, in the order of the variants (ties between equal words are irrelevant)
    let analyses: Vec<Analysis> = if mode == Mode::Exact {
        Vec::new()
    } else {
        let mut seen = HashSet::new();
        variants
            .iter()
            .filter(|v| seen.insert(v.as_str()))
            .flat_map(|v| idx.analyses(v))
            .collect()
    };
    let tokens = word_tokens(idx, mode, exact, &analyses);
    let token_terms: Vec<Term> = tokens.iter().map(|&t| Term::Token(t)).collect();
    let (primary, fallback) = match mode {
        Mode::Exact | Mode::SemiExact => (token_terms, Vec::new()),
        Mode::Root => {
            let roots: BTreeSet<u32> = analyses.iter().map(|a| a.root).collect();
            (roots.into_iter().map(Term::Root).collect(), token_terms)
        }
        Mode::Stem => {
            let whole: BTreeSet<u32> = analyses
                .iter()
                .filter(|a| a.mp == 0)
                .map(|a| a.root)
                .collect();
            let stems: BTreeSet<(u32, u32)> = analyses
                .iter()
                .filter(|a| !whole.contains(&a.root))
                .map(|a| (a.root, a.mp))
                .collect();
            let primary = whole
                .into_iter()
                .map(Term::Root)
                .chain(stems.into_iter().map(|(r, m)| Term::Stem(r, m)))
                .collect();
            (primary, token_terms)
        }
    };
    Ok(WordPlan {
        tokens,
        primary,
        fallback,
    })
}

pub(crate) struct WordHit {
    pub(crate) tokens: Vec<TokenId>,
    pub(crate) rows: Vec<Row>,
}

/// The tokens of a word as typed, no spelling forgiven.
pub(crate) fn typed_tokens<I: MorphIndex>(
    idx: &I,
    mode: Mode,
    word: &str,
) -> Result<Vec<TokenId>, SearchError> {
    Ok(word_plan(idx, mode, &[word.to_owned()])?.tokens)
}

/// The tokens a word of the query found ([`word_hit`]'s): its rows are read only when what they are decides it.
pub(crate) fn word_tokens_found<I: MorphIndex>(
    idx: &I,
    spec: &Search<'_>,
    word: &str,
) -> Result<Vec<TokenId>, SearchError> {
    if spec.misspell
        && matches!(spec.mode, Mode::Stem | Mode::Root)
        && spec.combine != Combine::Nearest
    {
        return Ok(word_hit(idx, spec, word)?.tokens);
    }
    let variants = if spec.misspell && spec.combine == Combine::Nearest {
        further(idx, spec.mode, word)
    } else {
        word_variants(word, spec.misspell)
    };
    Ok(word_plan(idx, spec.mode, &variants)?.tokens)
}

/// The spellings of a word tried beyond the engine's own ([`near_variants`]).
fn further<I: MorphIndex>(idx: &I, mode: Mode, word: &str) -> Vec<String> {
    let known = |letters: &str| !idx.exact_tokens(letters, &[]).is_empty();
    let analysed = |v: &str| mode != Mode::Exact && !idx.analyses(v).is_empty();
    near_variants(word, known, analysed)
}

/// What a word of the query finds, its spelling forgiven when asked: as the engine does, and further for the nearest
/// search ([`near_variants`]), and for a search by root or by stem that would find nothing (the engine forgives no word
/// of many letters: «الامانات»).
pub(crate) fn word_hit<I: MorphIndex>(
    idx: &I,
    spec: &Search<'_>,
    word: &str,
) -> Result<WordHit, SearchError> {
    let further = || further(idx, spec.mode, word);
    if spec.misspell && spec.combine == Combine::Nearest {
        return variants_hit(idx, spec.mode, &further());
    }
    let hit = variants_hit(idx, spec.mode, &word_variants(word, spec.misspell))?;
    if hit.rows.is_empty() && spec.misspell && matches!(spec.mode, Mode::Stem | Mode::Root) {
        return variants_hit(idx, spec.mode, &further());
    }
    Ok(hit)
}

/// The rows of a word given with its spellings.
fn variants_hit<I: MorphIndex>(
    idx: &I,
    mode: Mode,
    variants: &[String],
) -> Result<WordHit, SearchError> {
    let plan = word_plan(idx, mode, variants)?;
    let mut rows = idx.rows_of(&plan.primary)?;
    if rows.is_empty() {
        rows = idx.rows_of(&plan.fallback)?;
    }
    Ok(WordHit {
        tokens: plan.tokens,
        rows,
    })
}

/// What a word of the query finds when the texts with it are to be left out: a misspelling forgiven more narrowly
/// ([`excluded_variants`]).
fn excluded_hit<I: MorphIndex>(
    idx: &I,
    spec: &Search<'_>,
    word: &str,
) -> Result<WordHit, SearchError> {
    if !spec.misspell {
        return variants_hit(idx, spec.mode, &[word.to_owned()]);
    }
    let failed = std::cell::Cell::new(None);
    let rows = |v: &str| {
        let lm = letters_and_marks(v);
        let tokens = idx.exact_tokens(&lm.letters, &lm.mark_keys());
        if tokens.is_empty() {
            return 0;
        }
        let terms: Vec<Term> = tokens.into_iter().map(Term::Token).collect();
        match idx.rows_of(&terms) {
            Ok(rows) => rows.len(),
            Err(e) => {
                failed.set(Some(e));
                0
            }
        }
    };
    let analysed = |v: &str| spec.mode != Mode::Exact && !idx.analyses(v).is_empty();
    let variants = excluded_variants(word, rows, analysed);
    if let Some(e) = failed.take() {
        return Err(e.into());
    }
    variants_hit(idx, spec.mode, &variants)
}

/// Runs a search; the rows come back ascending, as the engine returns them.
///
/// # Errors
/// [`SearchError::NoWords`] for an empty query, [`SearchError::Pattern`] for a bad wildcard pattern,
/// [`SearchError::Index`] when the index cannot be read.
pub fn search<I: MorphIndex>(idx: &I, spec: &Search<'_>) -> Result<Vec<Row>, SearchError> {
    combined(idx, spec, word_hit)
}

/// The rows a search *without* these words leaves out: as [`search`], in the same mode, but a misspelling is forgiven
/// only so far that no other word goes unseen ([`excluded_variants`]).
///
/// # Errors
/// As [`search`].
pub fn excluded<I: MorphIndex>(idx: &I, spec: &Search<'_>) -> Result<Vec<Row>, SearchError> {
    combined(idx, spec, excluded_hit)
}

/// The rows of the words of a query (`of`: what one finds), combined.
fn combined<I: MorphIndex>(
    idx: &I,
    spec: &Search<'_>,
    of: impl Fn(&I, &Search<'_>, &str) -> Result<WordHit, SearchError>,
) -> Result<Vec<Row>, SearchError> {
    let words = query_words(&normalise_query(spec.text));
    if words.is_empty() {
        return Err(SearchError::NoWords);
    }
    let hits: Vec<WordHit> = words
        .iter()
        .map(|w| of(idx, spec, w))
        .collect::<Result<_, _>>()?;
    let (tokens, mut rows): (Vec<Vec<TokenId>>, Vec<Vec<Row>>) =
        hits.into_iter().map(|h| (h.tokens, h.rows)).unzip();
    let mut found = std::mem::take(&mut rows[0]);
    for other in rows.into_iter().skip(1) {
        found = match spec.combine {
            Combine::Any => union_sorted(found, other),
            Combine::All | Combine::Phrase | Combine::Nearest => intersect_sorted(&found, &other),
        };
    }
    if spec.combine == Combine::Phrase && tokens.len() > 1 {
        let words: Vec<&[TokenId]> = tokens.iter().map(Vec::as_slice).collect();
        found = idx.phrase_rows(&found, &words)?;
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::search::index::MemIndex;
    use crate::search::lexical::wildcard_regex;

    use crate::search::testdata::toy;

    fn run(ix: &MemIndex, mode: Mode, text: &str, combine: Combine) -> Vec<u32> {
        search(
            ix,
            &Search {
                mode,
                text,
                combine,
                misspell: false,
            },
        )
        .unwrap()
    }

    #[test]
    fn exact_matches_letters_and_checks_harakat() {
        let ix = toy();
        assert_eq!(run(&ix, Mode::Exact, "كتاب", Combine::Any), [2, 3]);
        assert_eq!(run(&ix, Mode::Exact, "كَتب", Combine::Any), [0, 4]);
        assert_eq!(
            run(&ix, Mode::Exact, "كُتب", Combine::Any),
            Vec::<u32>::new()
        );
    }

    #[test]
    fn the_rows_left_out_are_those_of_the_words_in_their_mode() {
        let ix = toy();
        let out = |mode, text, combine, misspell| {
            let spec = Search {
                mode,
                text,
                combine,
                misspell,
            };
            excluded(&ix, &spec).unwrap()
        };
        assert_eq!(out(Mode::Exact, "كتاب", Combine::Any, true), [2, 3]);
        assert_eq!(out(Mode::Exact, "في كتاب", Combine::Phrase, true), [2]);
        assert_eq!(
            out(Mode::Root, "كاتب", Combine::Any, false),
            [0, 1, 2, 3, 4]
        );
        // the engine reads «البيه» as «البية» too; left out, it is that one alone, which is in no text
        assert_eq!(
            out(Mode::Exact, "البيه", Combine::Any, true),
            Vec::<u32>::new()
        );
        assert_eq!(
            excluded(
                &ix,
                &Search {
                    mode: Mode::Exact,
                    text: " ",
                    combine: Combine::Any,
                    misspell: true
                }
            ),
            Err(SearchError::NoWords)
        );
    }

    #[test]
    fn exact_supports_wildcards() {
        let ix = toy();
        assert_eq!(run(&ix, Mode::Exact, "كت*", Combine::Any), [0, 2, 3, 4]);
        assert_eq!(run(&ix, Mode::Exact, "ك?تب", Combine::Any), [1]);
    }

    #[test]
    fn root_returns_every_row_of_the_root() {
        let ix = toy();
        assert_eq!(run(&ix, Mode::Root, "كتب", Combine::Any), [0, 1, 2, 3, 4]);
    }

    #[test]
    fn stem_with_a_pattern_uses_the_stem_rows_and_without_one_the_root_rows() {
        let ix = toy();
        assert_eq!(run(&ix, Mode::Stem, "كتاب", Combine::Any), [2, 3]);
        assert_eq!(run(&ix, Mode::Stem, "كتب", Combine::Any), [0, 1, 2, 3, 4]);
    }

    #[test]
    fn semi_exact_ands_the_keys_of_an_analysis() {
        let ix = toy();
        // كاتب: root 10 AND pattern 3 -> token 1 only, plus its exact token
        assert_eq!(run(&ix, Mode::SemiExact, "كاتب", Combine::Any), [1]);
    }

    #[test]
    fn unknown_word_falls_back_to_its_exact_tokens() {
        let ix = toy();
        assert_eq!(run(&ix, Mode::Root, "البيت", Combine::Any), [1, 4]);
    }

    #[test]
    fn any_all_and_phrase_combine_words() {
        let ix = toy();
        assert_eq!(run(&ix, Mode::Exact, "كاتب كتاب", Combine::Any), [1, 2, 3]);
        assert_eq!(run(&ix, Mode::Exact, "في كتب", Combine::All), [0, 4]);
        // phrase: "في" then "كتاب" at consecutive positions: row 2 only
        assert_eq!(run(&ix, Mode::Exact, "في كتاب", Combine::Phrase), [2]);
        // the reverse order does not occur
        assert_eq!(
            run(&ix, Mode::Exact, "كتاب في", Combine::Phrase),
            Vec::<u32>::new()
        );
        // "في كتب": row 4 has في at 2 and كتب at 3
        assert_eq!(run(&ix, Mode::Exact, "في كتب", Combine::Phrase), [4]);
    }

    #[test]
    fn a_word_with_tatweel_finds_what_the_word_finds_in_every_mode() {
        let ix = toy();
        for mode in [Mode::Exact, Mode::SemiExact, Mode::Stem, Mode::Root] {
            for (plain, drawn) in [
                ("كتب", "كـتـب"),
                ("كاتب", "كاتـب"),
                ("في كتاب", "فـي كتـاب"),
            ] {
                for combine in [Combine::Any, Combine::All, Combine::Phrase] {
                    assert_eq!(
                        run(&ix, mode, drawn, combine),
                        run(&ix, mode, plain, combine),
                        "{mode:?} {drawn} {combine:?}"
                    );
                }
            }
        }
        // the root of كتب, not only its exact token (rows 0 and 4)
        assert_eq!(run(&ix, Mode::Root, "كـتب", Combine::Any), [0, 1, 2, 3, 4]);
    }

    #[test]
    fn invisible_marks_and_other_spaces_do_not_hide_a_word() {
        let ix = toy();
        assert_eq!(run(&ix, Mode::Exact, "كتاب\u{200F}", Combine::Any), [2, 3]);
        assert_eq!(run(&ix, Mode::Exact, "ك\u{200C}تاب", Combine::Any), [2, 3]);
        assert_eq!(
            run(&ix, Mode::Exact, "في\u{00A0}كتاب", Combine::Phrase),
            run(&ix, Mode::Exact, "في كتاب", Combine::Phrase)
        );
        let only_marks = Search {
            mode: Mode::Exact,
            text: "\u{200F}\u{00A0}\u{0640}",
            combine: Combine::Any,
            misspell: false,
        };
        assert_eq!(search(&ix, &only_marks), Err(SearchError::NoWords));
    }

    #[test]
    fn the_order_of_a_shadda_and_its_vowel_changes_nothing() {
        // one word printed with the shadda first, as nearly all are, and one with the vowel first
        let mut ix = toy();
        ix.add_token(5, "الدين", vec!["7:\u{0651}".into(), "8:\u{0650}".into()]);
        ix.add_token(6, "ثم", vec!["5:\u{064E}".into(), "6:\u{0651}".into()]);
        ix.finish();
        ix.token_rows.insert(5, vec![7]);
        ix.token_rows.insert(6, vec![8]);
        ix.analyses
            .insert("الد\u{0651}\u{0650}ين".into(), ix.analyses["كتاب"].clone());
        for typed in ["الد\u{0651}\u{0650}ين", "الد\u{0650}\u{0651}ين"] {
            assert_eq!(run(&ix, Mode::Exact, typed, Combine::Any), [7], "{typed}");
            assert_eq!(
                run(&ix, Mode::Exact, &format!("{typed}*"), Combine::Any),
                [7]
            );
            assert_eq!(run(&ix, Mode::Stem, typed, Combine::Any), [2, 3], "{typed}");
        }
        for typed in ["ثم\u{064E}\u{0651}", "ثم\u{0651}\u{064E}"] {
            assert_eq!(run(&ix, Mode::Exact, typed, Combine::Any), [8], "{typed}");
        }
        assert!(run(&ix, Mode::Exact, "الد\u{064E}\u{0651}ين", Combine::Any).is_empty());
    }

    #[test]
    fn the_literal_prefix_is_what_every_pattern_starts_with() {
        #[derive(serde::Deserialize)]
        struct Word {
            letters: String,
        }
        #[derive(serde::Deserialize)]
        struct Golden {
            words: Vec<Word>,
        }
        let golden: Golden =
            serde_json::from_str(include_str!("../../tests/fixtures/lexical_golden.json")).unwrap();
        let mut checked = 0;
        for w in golden.words {
            let Some(rx) = wildcard_regex(&w.letters) else {
                continue;
            };
            let prefix = literal_prefix(&w.letters);
            let literal = format!("^{}", regex::escape(&prefix));
            assert!(
                rx.starts_with(&literal),
                "{} -> {rx} vs {prefix}",
                w.letters
            );
            // nothing after the prefix is literal before a wildcard
            assert!(
                prefix.is_empty() || !rx[literal.len()..].starts_with(|c: char| c != '.'),
                "{} -> {rx} vs {prefix}",
                w.letters
            );
            checked += 1;
        }
        assert!(checked > 5, "{checked} wildcard words in the golden file");
        assert_eq!(literal_prefix("كت*"), "كت");
        assert_eq!(literal_prefix("ك?ب"), "ك");
        assert_eq!(literal_prefix("ك\u{061F}ب"), "ك");
        assert_eq!(literal_prefix("*ون"), "");
    }

    /// An index whose reads fail.
    struct Broken(MemIndex);

    impl MorphIndex for Broken {
        fn exact_tokens(&self, letters: &str, marks: &[String]) -> Vec<TokenId> {
            self.0.exact_tokens(letters, marks)
        }
        fn written_tokens(&self, letters: &str, marks: &[String]) -> Vec<TokenId> {
            self.0.written_tokens(letters, marks)
        }
        fn pattern_tokens(&self, patterns: &[WordPattern]) -> Vec<TokenId> {
            self.0.pattern_tokens(patterns)
        }
        fn key_tokens(&self, key: u32) -> std::borrow::Cow<'_, [TokenId]> {
            self.0.key_tokens(key)
        }
        fn rows_of(&self, _: &[Term]) -> Result<Vec<Row>, ReadError> {
            Err(ReadError("disk".into()))
        }
        fn analyses(&self, word: &str) -> Vec<Analysis> {
            self.0.analyses(word)
        }
        fn phrase_rows(&self, _: &[Row], _: &[&[TokenId]]) -> Result<Vec<Row>, ReadError> {
            Err(ReadError("disk".into()))
        }
    }

    #[test]
    fn an_index_that_cannot_be_read_is_an_error_not_an_empty_answer() {
        let ix = Broken(toy());
        for combine in [Combine::Any, Combine::Phrase] {
            let spec = Search {
                mode: Mode::Exact,
                text: "في كتاب",
                combine,
                misspell: false,
            };
            assert_eq!(
                search(&ix, &spec),
                Err(SearchError::Index(ReadError("disk".into())))
            );
        }
    }

    #[test]
    fn misspelt_variants_of_a_pattern_are_found_in_one_pass() {
        let mut ix = toy();
        ix.add_token(5, "أكتب", vec![]);
        ix.add_token(6, "إكلب", vec![]);
        ix.finish();
        ix.token_rows.insert(5, vec![7]);
        ix.token_rows.insert(6, vec![8]);
        let spec = |text, misspell| Search {
            mode: Mode::Exact,
            text,
            combine: Combine::Any,
            misspell,
        };
        // the variants keep `?` (the engine trims only `*`): أك?ب إك?ب آك?ب, each read by its prefix's range
        assert_eq!(search(&ix, &spec("اك?ب", true)).unwrap(), [7, 8]);
        assert_eq!(
            search(&ix, &spec("اك?ب", false)).unwrap(),
            Vec::<u32>::new()
        );
        // with a leading `*` the word itself has no prefix: one pass over every token for all the patterns
        assert_eq!(search(&ix, &spec("*اك?ب", true)).unwrap(), [7, 8]);
        assert_eq!(search(&ix, &spec("*تب", false)).unwrap(), [0, 1, 4, 7]);
    }

    #[test]
    fn empty_query_is_an_error() {
        let ix = toy();
        let spec = Search {
            mode: Mode::Exact,
            text: " +- ",
            combine: Combine::Any,
            misspell: false,
        };
        assert_eq!(search(&ix, &spec), Err(SearchError::NoWords));
    }

    #[test]
    fn misspelling_adds_variants() {
        let mut ix = toy();
        ix.add_token(5, "أحمد", vec![]);
        ix.finish();
        ix.token_rows.insert(5, vec![7]);
        let spec = Search {
            mode: Mode::Exact,
            text: "احمد",
            combine: Combine::Any,
            misspell: true,
        };
        assert_eq!(search(&ix, &spec).unwrap(), [7]);
        let spec = Search {
            misspell: false,
            ..spec
        };
        assert_eq!(search(&ix, &spec).unwrap(), Vec::<u32>::new());
    }

    #[test]
    fn a_long_word_misspelled_is_forgiven_by_root_where_the_engine_forgives_none() {
        let mut ix = toy();
        ix.add_token(5, "الأمانات", vec![]);
        ix.finish();
        ix.token_rows.insert(5, vec![3]);
        ix.keys.insert(20, vec![5]);
        ix.root_rows.insert(20, vec![2, 3]);
        let a = Analysis {
            root: 20,
            mp: 0,
            feats: [0; 6],
        };
        ix.analyses.insert("الأمانات".into(), vec![a]);
        let run = |mode, combine, misspell| {
            let text = "الامانات";
            let spec = Search {
                mode,
                text,
                combine,
                misspell,
            };
            search(&ix, &spec).unwrap()
        };
        assert_eq!(run(Mode::Root, Combine::All, true), [2, 3]);
        assert_eq!(run(Mode::Exact, Combine::Nearest, true), [3]);
        // as the engine: the exact search finds none, nor any without the tolerance
        assert_eq!(run(Mode::Exact, Combine::All, true), [0_u32; 0]);
        assert_eq!(run(Mode::Root, Combine::Nearest, false), [0_u32; 0]);
    }
}
