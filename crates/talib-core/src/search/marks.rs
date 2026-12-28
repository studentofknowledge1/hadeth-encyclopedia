//! The words of a text that a search matched, by their places in it: what a result list and the reader mark. The same
//! tokens the search looked up are looked for in the text ([`crate::search::query`]), so a word is marked when, and
//! only when, the search took it for one of the words asked, in the mode it was made in: nobody else has to guess it
//! from the letters.

use crate::search::index::{MorphIndex, TokenId};
use crate::search::lexical::{letters_and_marks, normalise_query, parts_words, query_words};
use crate::search::query::{Combine, Search, SearchError, word_tokens_found};

/// A word matched: its place in the text as stored (with its markup) and which of the words asked it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
#[schema(as = WordMark)]
pub struct Mark {
    /// where the word starts in the text as `GET /v1/nodes/{id}` gives it, in UTF-16 code units (a JavaScript string's)
    pub start: usize,
    /// where it ends
    pub end: usize,
    /// which of the words asked, counted from 0 over the search's text, then over its other criteria's
    pub word: usize,
}

/// A word of a text: as written, and its place ([`Mark`]).
#[derive(Debug, Clone, PartialEq, Eq)]
struct Written {
    word: String,
    start: usize,
    end: usize,
}

/// The character an entity (`&quot;`, `&#x22;`) at the start of `tail` stands for, and its length in bytes.
pub(crate) fn entity(tail: &str) -> Option<(char, usize)> {
    let end = tail.find(';').filter(|&end| end <= 10)?;
    let c = match tail.get(1..end)? {
        "quot" => Some('"'),
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "apos" => Some('\''),
        n => n
            .strip_prefix("#x")
            .and_then(|h| u32::from_str_radix(h, 16).ok())
            .or_else(|| n.strip_prefix('#').and_then(|d| d.parse().ok()))
            .and_then(char::from_u32),
    };
    c.map(|c| (c, end + 1))
}

/// The words of a text as the index cuts them, with their places: a tag parts the words on either side, an entity is
/// its character.
fn written(content: &str) -> Vec<Written> {
    let mut out: Vec<Written> = Vec::new();
    let mut word = String::new();
    let (mut start, mut at) = (0, 0);
    let mut rest = content;
    while let Some(first) = rest.chars().next() {
        let (c, bytes) = match first {
            '<' => (' ', rest.find('>').map_or(rest.len(), |end| end + 1)),
            '&' => entity(rest).unwrap_or(('&', 1)),
            c => (c, c.len_utf8()),
        };
        let (piece, after) = rest.split_at(bytes);
        if !parts_words(c) {
            if word.is_empty() {
                start = at;
            }
            word.push(c);
        } else if !word.is_empty() {
            out.push(Written {
                word: std::mem::take(&mut word),
                start,
                end: at,
            });
        }
        at += piece.encode_utf16().count();
        rest = after;
    }
    if !word.is_empty() {
        out.push(Written {
            word,
            start,
            end: at,
        });
    }
    out
}

/// The words of one criterion: the tokens each one takes, and whether they are asked one after another.
struct Asked {
    words: Vec<Vec<TokenId>>,
    combine: Combine,
}

/// What some searches (a search's text and its other criteria) mark in any text of the index `idx`.
pub(crate) struct Marker<'a, I> {
    idx: &'a I,
    asked: Vec<Asked>,
}

impl<'a, I: MorphIndex> Marker<'a, I> {
    /// # Errors
    /// As [`crate::search::query::search`]: a criterion without words, a bad pattern, an index that cannot be read.
    pub(crate) fn new(idx: &'a I, searches: &[Search<'_>]) -> Result<Self, SearchError> {
        let asked = searches
            .iter()
            .map(|spec| {
                let words = query_words(&normalise_query(spec.text));
                if words.is_empty() {
                    return Err(SearchError::NoWords);
                }
                Ok(Asked {
                    words: words
                        .iter()
                        .map(|w| word_tokens_found(idx, spec, w))
                        .collect::<Result<_, _>>()?,
                    combine: spec.combine,
                })
            })
            .collect::<Result<_, _>>()?;
        Ok(Self { idx, asked })
    }

    /// The words matched in a text, in their order, each once. Where the words asked stand in it one after another, a
    /// search for the phrase or for the nearest texts ([`Combine::Phrase`], [`Combine::Nearest`]) found it for them,
    /// so they are marked there and not wherever one of them is said again.
    pub(crate) fn marks(&self, content: &str) -> Vec<Mark> {
        let text = written(content);
        let tokens: Vec<Vec<TokenId>> = text
            .iter()
            .map(|w| {
                let lm = letters_and_marks(&w.word);
                self.idx.written_tokens(&lm.letters, &lm.mark_keys())
            })
            .collect();
        let mut found: Vec<Option<usize>> = vec![None; text.len()];
        let mut first = 0;
        for a in &self.asked {
            for (at, k) in a.places(&tokens) {
                found[at].get_or_insert(first + k);
            }
            first += a.words.len();
        }
        text.iter()
            .zip(found)
            .filter_map(|(w, k)| {
                Some(Mark {
                    start: w.start,
                    end: w.end,
                    word: k?,
                })
            })
            .collect()
    }
}

impl Asked {
    /// Whether a word of a text is the `k`-th word asked.
    fn is(&self, word: &[TokenId], k: usize) -> bool {
        word.iter().any(|t| self.words[k].binary_search(t).is_ok())
    }

    /// The words matched: their places among the text's words (`tokens`), and which word asked each is.
    fn places(&self, tokens: &[Vec<TokenId>]) -> Vec<(usize, usize)> {
        let n = self.words.len();
        let ordered = matches!(self.combine, Combine::Phrase | Combine::Nearest) && n > 1;
        if ordered {
            let runs: Vec<(usize, usize)> = tokens
                .windows(n)
                .enumerate()
                .filter(|(_, w)| w.iter().enumerate().all(|(k, t)| self.is(t, k)))
                .flat_map(|(at, _)| (0..n).map(move |k| (at + k, k)))
                .collect();
            if !runs.is_empty() || self.combine == Combine::Phrase {
                return runs;
            }
        }
        tokens
            .iter()
            .enumerate()
            .filter_map(|(at, t)| (0..n).find(|&k| self.is(t, k)).map(|k| (at, k)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::search::index::MemIndex;
    use crate::search::lexical::text_words;
    use crate::search::query::Mode;
    use crate::search::testdata::toy;

    fn spec(mode: Mode, combine: Combine, text: &str) -> Search<'_> {
        Search {
            mode,
            text,
            combine,
            misspell: false,
        }
    }

    /// The words marked, as written in the text, each with the word asked it is.
    fn marked(ix: &MemIndex, searches: &[Search<'_>], content: &str) -> Vec<(String, usize)> {
        let units: Vec<u16> = content.encode_utf16().collect();
        Marker::new(ix, searches)
            .unwrap()
            .marks(content)
            .into_iter()
            .map(|m| {
                let text = String::from_utf16(&units[m.start..m.end]).unwrap();
                (text, m.word)
            })
            .collect()
    }

    fn words(ix: &MemIndex, mode: Mode, text: &str, content: &str) -> Vec<String> {
        marked(ix, &[spec(mode, Combine::Any, text)], content)
            .into_iter()
            .map(|(w, _)| w)
            .collect()
    }

    #[test]
    fn the_words_are_cut_as_the_index_cuts_them_with_their_places() {
        for text in [
            "",
            "كتب",
            "<متن ربط=\"5\">قال: «كَتَبَ»</متن>، ثم<نه/>كتاب",
            "a &amp; b &quot;كتب&quot; &#1603;تب &unknown; & <",
            "😀 كتب <x>😀</x> في",
            "16 <x>16</x>- حدثنا الله -صلى؟ نعم",
            "لم يغلق <متن",
        ] {
            let units: Vec<u16> = text.encode_utf16().collect();
            let cut = written(text);
            let plain = crate::search::book::plain(text);
            assert_eq!(
                cut.iter().map(|w| w.word.as_str()).collect::<Vec<_>>(),
                text_words(&plain).collect::<Vec<_>>(),
                "{text}"
            );
            for w in cut.iter().filter(|_| !text.contains('&')) {
                assert_eq!(String::from_utf16_lossy(&units[w.start..w.end]), w.word);
            }
        }
    }

    #[test]
    fn each_mode_marks_the_words_it_matches_and_no_other() {
        let ix = toy();
        let text = "<متن>كَتب كاتب، في كتاب البيت</متن>";
        assert_eq!(words(&ix, Mode::Exact, "كتاب", text), ["كتاب"]);
        // a haraka asked must be on the word
        assert_eq!(words(&ix, Mode::Exact, "كُتب", text), [""; 0]);
        assert_eq!(words(&ix, Mode::Exact, "كت*", text), ["كَتب", "كتاب"]);
        assert_eq!(words(&ix, Mode::Stem, "كتاب", text), ["كتاب"]);
        assert_eq!(
            words(&ix, Mode::Root, "كتاب", text),
            ["كَتب", "كاتب", "كتاب"]
        );
        // letters that hold the word asked, or are held in it, are another word
        assert_eq!(words(&ix, Mode::Exact, "في", "وفي في فيه"), ["في"]);
    }

    #[test]
    fn a_word_written_with_other_harakat_than_the_token_found_is_not_marked() {
        let mut ix = toy();
        ix.add_token(5, "كتب", vec!["3:\u{064F}".into()]);
        ix.finish();
        assert_eq!(words(&ix, Mode::Exact, "كَتب", "كُتب كَتب كتب"), ["كَتب"]);
    }

    #[test]
    fn a_phrase_found_is_marked_where_it_stands_and_else_each_word() {
        let ix = toy();
        let near =
            |text, content| marked(&ix, &[spec(Mode::Exact, Combine::Nearest, text)], content);
        let own = |v: &[(&str, usize)]| -> Vec<(String, usize)> {
            v.iter().map(|(w, k)| ((*w).to_owned(), *k)).collect()
        };
        assert_eq!(
            near("في كتاب", "كتاب البيت في كتاب"),
            own(&[("في", 0), ("كتاب", 1)])
        );
        assert_eq!(
            near("في كتاب", "كتاب البيت في"),
            own(&[("كتاب", 1), ("في", 0)])
        );
        let phrase = [spec(Mode::Exact, Combine::Phrase, "في كتاب")];
        // what stands between two words without letters of its own does not part them, as in the index
        for text in ["في - كتاب", "في -كتاب", "في ؟كتاب"] {
            assert_eq!(marked(&ix, &phrase, text), near("في كتاب", "في كتاب"));
        }
        assert_eq!(marked(&ix, &phrase, "كتاب البيت في"), []);
        // all the words of every criterion
        let two = [
            spec(Mode::Exact, Combine::Any, "في كتاب"),
            spec(Mode::Exact, Combine::Any, "البيت"),
        ];
        assert_eq!(
            marked(&ix, &two, "البيت كتاب"),
            own(&[("البيت", 2), ("كتاب", 1)])
        );
    }
}
