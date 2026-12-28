//! What the search needs from an index of a tokenised column, and an in-memory implementation.
//!
//! The data are the engine's own: a token dictionary with letters and harakat, the rows of
//! each token, the rows of each root and each (root, pattern), the token sets of the morphological keys,
//! and the analyses of query words. They were built into the Tantivy index once;
//! the app reads them from that index (`data/index`).

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

use thiserror::Error;

use crate::search::lexical::same_mark;

/// A token of the dictionary.
pub type TokenId = u32;
/// A row of the column (the engine's row ordinal).
pub type Row = u32;

/// `15000 + pattern id`: the key of a pattern.
pub const PATTERN_KEY: u32 = 15000;
/// `17000 + 255 * j + v`: the key of affix feature `j` with value `v`.
pub const FEATURE_KEY: u32 = 17000;
/// Distance between the keys of two affix features.
pub const FEATURE_SPAN: u32 = 255;

/// One analysis of a word: its root, pattern and six affix features (the analyser's own type).
pub use crate::morph::Analysis;

/// A term of the engine's own lists: what a query looks up in the index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Term {
    /// The rows of a token.
    Token(TokenId),
    /// The rows of a root.
    Root(u32),
    /// The rows of a (root, pattern) pair.
    Stem(u32, u32),
}

/// The tokens of a row, in order: token ids, the end offset of each token's positions, and all positions.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RowTokens {
    /// Token ids in the row.
    pub token_ids: Vec<TokenId>,
    /// `ends[k]` = number of positions up to and including token `k`.
    pub ends: Vec<u32>,
    /// Positions of the tokens (1-based word positions), token after token.
    pub positions: Vec<i32>,
}

/// The index could not be read (an I/O error on its files): an error, never an empty answer.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("the index cannot be read: {0}")]
pub struct ReadError(pub String);

/// A query word with wildcards: the anchored expression of its letters (matched on the UTF-8 bytes of a token's
/// letters), the letters before its first wildcard, and the harakat a token must carry.
#[derive(Debug, Clone)]
pub struct WordPattern {
    /// The anchored expression ([`crate::search::lexical::wildcard_regex`]).
    pub regex: regex::bytes::Regex,
    /// The letters before the first wildcard: every match starts with them (empty after a leading `*`).
    pub prefix: String,
    /// `"<position>:<haraka>"`, as for [`MorphIndex::exact_tokens`].
    pub marks: Vec<String>,
}

/// The index of one tokenised column.
pub trait MorphIndex {
    /// Tokens whose letters are `letters` and whose harakat contain all `marks` (`"<position>:<haraka>"`), whichever sign
    /// of a letter was written first ([`same_mark`]).
    fn exact_tokens(&self, letters: &str, marks: &[String]) -> Vec<TokenId>;
    /// The token of a word as written in a text: these letters with these harakat and no others.
    fn written_tokens(&self, letters: &str, marks: &[String]) -> Vec<TokenId>;
    /// Tokens (ascending, without repetition) that match one of the patterns, with its harakat.
    fn pattern_tokens(&self, patterns: &[WordPattern]) -> Vec<TokenId>;
    /// The tokens of a morphological key, ascending (empty when the key has no record).
    fn key_tokens(&self, key: u32) -> Cow<'_, [TokenId]>;
    /// The rows holding any of the terms, ascending and without repetition.
    ///
    /// # Errors
    /// [`ReadError`] when the index cannot be read.
    fn rows_of(&self, terms: &[Term]) -> Result<Vec<Row>, ReadError>;
    /// The analyses of a query word (empty when the word was never analysed).
    fn analyses(&self, word: &str) -> Vec<Analysis>;
    /// The candidate rows (ascending) in which the words occur at consecutive positions, in order: word `i` (one of
    /// the ascending tokens `words[i]`) at position `p + i`, for one `p`.
    ///
    /// # Errors
    /// [`ReadError`] when the index cannot be read.
    fn phrase_rows(&self, candidates: &[Row], words: &[&[TokenId]]) -> Result<Vec<Row>, ReadError>;
}

/// The union of two ascending lists without repetition.
#[must_use]
pub fn union_sorted(a: Vec<u32>, b: Vec<u32>) -> Vec<u32> {
    if a.is_empty() {
        return b;
    }
    if b.is_empty() {
        return a;
    }
    let mut out = Vec::with_capacity(a.len() + b.len());
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        match a[i].cmp(&b[j]) {
            std::cmp::Ordering::Less => {
                out.push(a[i]);
                i += 1;
            }
            std::cmp::Ordering::Greater => {
                out.push(b[j]);
                j += 1;
            }
            std::cmp::Ordering::Equal => {
                out.push(a[i]);
                i += 1;
                j += 1;
            }
        }
    }
    out.extend_from_slice(&a[i..]);
    out.extend_from_slice(&b[j..]);
    out
}

/// The intersection of two ascending lists without repetition.
#[must_use]
pub fn intersect_sorted(a: &[u32], b: &[u32]) -> Vec<u32> {
    let mut out = Vec::with_capacity(a.len().min(b.len()));
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        match a[i].cmp(&b[j]) {
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
            std::cmp::Ordering::Equal => {
                out.push(a[i]);
                i += 1;
                j += 1;
            }
        }
    }
    out
}

/// A token as loaded.
#[derive(Debug, Clone)]
pub struct TokenInfo {
    /// Letters without harakat.
    pub letters: String,
    /// Harakat as `"<position>:<haraka>"`.
    pub marks: Vec<String>,
}

/// An index held in memory.
#[derive(Debug, Default)]
pub struct MemIndex {
    /// Tokens by id.
    pub tokens: Vec<TokenInfo>,
    by_letters: HashMap<String, Vec<TokenId>>,
    /// Token sets of the keys.
    pub keys: HashMap<u32, Vec<TokenId>>,
    /// Rows per token.
    pub token_rows: HashMap<TokenId, Vec<Row>>,
    /// Rows per root.
    pub root_rows: HashMap<u32, Vec<Row>>,
    /// Rows per (root, pattern).
    pub stem_rows: HashMap<(u32, u32), Vec<Row>>,
    /// Analyses per word.
    pub analyses: HashMap<String, Vec<Analysis>>,
    /// Tokens per row (only needed for phrases).
    pub row_tokens: HashMap<Row, RowTokens>,
}

impl MemIndex {
    /// Adds a token with the given id and rebuilds nothing: call [`MemIndex::finish`] after the last one.
    pub fn add_token(&mut self, id: TokenId, letters: &str, marks: Vec<String>) {
        let at = id as usize;
        if self.tokens.len() <= at {
            self.tokens.resize(
                at + 1,
                TokenInfo {
                    letters: String::new(),
                    marks: Vec::new(),
                },
            );
        }
        self.tokens[at] = TokenInfo {
            letters: letters.to_string(),
            marks,
        };
    }

    /// Builds the lookup by letters once all tokens are added.
    pub fn finish(&mut self) {
        self.by_letters.clear();
        for (id, t) in self.tokens.iter().enumerate() {
            if !t.letters.is_empty() {
                self.by_letters
                    .entry(t.letters.clone())
                    .or_default()
                    .push(u32::try_from(id).unwrap_or(u32::MAX));
            }
        }
    }
}

/// Whether a token has all the harakat wanted, each on its letter ([`same_mark`]).
pub(crate) fn has_all(token_marks: &[String], wanted: &[String]) -> bool {
    wanted
        .iter()
        .all(|w| token_marks.iter().any(|m| same_mark(m, w)))
}

impl MorphIndex for MemIndex {
    fn exact_tokens(&self, letters: &str, marks: &[String]) -> Vec<TokenId> {
        self.by_letters
            .get(letters)
            .into_iter()
            .flatten()
            .copied()
            .filter(|&t| has_all(&self.tokens[t as usize].marks, marks))
            .collect()
    }

    fn written_tokens(&self, letters: &str, marks: &[String]) -> Vec<TokenId> {
        self.exact_tokens(letters, marks)
            .into_iter()
            .filter(|&t| self.tokens[t as usize].marks.len() == marks.len())
            .collect()
    }

    fn pattern_tokens(&self, patterns: &[WordPattern]) -> Vec<TokenId> {
        self.tokens
            .iter()
            .enumerate()
            .filter(|(_, t)| {
                patterns
                    .iter()
                    .any(|p| p.regex.is_match(t.letters.as_bytes()) && has_all(&t.marks, &p.marks))
            })
            .map(|(i, _)| u32::try_from(i).unwrap_or(u32::MAX))
            .collect()
    }

    fn key_tokens(&self, key: u32) -> Cow<'_, [TokenId]> {
        Cow::Borrowed(self.keys.get(&key).map_or(&[], Vec::as_slice))
    }

    fn rows_of(&self, terms: &[Term]) -> Result<Vec<Row>, ReadError> {
        let mut out: Vec<Row> = Vec::new();
        for t in terms {
            let rows = match *t {
                Term::Token(t) => self.token_rows.get(&t),
                Term::Root(r) => self.root_rows.get(&r),
                Term::Stem(r, m) => self.stem_rows.get(&(r, m)),
            };
            out.extend(rows.into_iter().flatten().copied());
        }
        out.sort_unstable();
        out.dedup();
        Ok(out)
    }

    fn analyses(&self, word: &str) -> Vec<Analysis> {
        self.analyses.get(word).cloned().unwrap_or_default()
    }

    fn phrase_rows(&self, candidates: &[Row], words: &[&[TokenId]]) -> Result<Vec<Row>, ReadError> {
        let n = words.len();
        let mut out = Vec::new();
        for &row in candidates {
            let Some(rt) = self.row_tokens.get(&row) else {
                continue;
            };
            // per word: the positions where one of its tokens occurs
            let mut at: Vec<HashSet<i64>> = vec![HashSet::new(); n];
            let mut start = 0usize;
            for (k, &tok) in rt.token_ids.iter().enumerate() {
                let end = rt.ends[k] as usize;
                for (i, w) in words.iter().enumerate() {
                    if w.contains(&tok) {
                        at[i].extend(rt.positions[start..end].iter().map(|&p| i64::from(p)));
                    }
                }
                start = end;
            }
            let mut starts: HashMap<i64, usize> = HashMap::new();
            for (i, set) in at.iter().enumerate() {
                let i = i64::try_from(i).unwrap_or(0);
                for &p in set {
                    *starts.entry(p - i).or_default() += 1;
                }
            }
            if starts.values().any(|&c| c == n) {
                out.push(row);
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorted_lists_merge_and_intersect() {
        assert_eq!(union_sorted(vec![1, 3, 5], vec![2, 3, 9]), [1, 2, 3, 5, 9]);
        assert_eq!(union_sorted(vec![], vec![4]), [4]);
        assert_eq!(union_sorted(vec![4], vec![]), [4]);
        assert_eq!(intersect_sorted(&[1, 3, 5, 7], &[0, 3, 7, 8]), [3, 7]);
        assert!(intersect_sorted(&[1, 2], &[]).is_empty());
        assert!(intersect_sorted(&[1, 2], &[3, 4]).is_empty());
    }
}
