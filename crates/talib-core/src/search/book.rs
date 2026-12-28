//! The search in one book that the index does not hold: a service book (شرح، تخريج، تراجم…), read whole into
//! memory when it is first searched and searched there with the engine's own four functions and combinations.
//!
//! The index (`data/index`) holds the hadith paragraphs only. A service book is searched by
//! its own words: its passages (leaves) are cut as the index cuts a text ([`lexical::text_words`]), each word a form
//! (letters and harakat, as a token of the index). A form whose letters are a token of the index takes the index's
//! analyses of those tokens (their morphological keys); another form takes the analyses the search gives a query
//! word outside the corpus (the dictionary's, else the word analyser's). So a word means in a service book what it
//! means in the hadith books, in every mode.

use std::borrow::Cow;
use std::collections::HashMap;

use rusqlite::Connection;

use crate::search::index::{
    Analysis, MorphIndex, ReadError, Row, Term, TokenId, WordPattern, has_all,
};
use crate::search::lexical;
use crate::search::marks::{Mark, Marker, entity};
use crate::search::nearest::{Rank, nearest};
use crate::search::query::{Search, SearchError};
use crate::text::{CodecError, Dictionary, TextDecoder, dictionary_id, frame_dictionary_id};

/// Why a book's passages cannot be read.
#[derive(Debug, thiserror::Error)]
pub enum PassageError {
    #[error("sqlite: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("a text of node {node}: {source}")]
    Text {
        node: i64,
        #[source]
        source: CodecError,
    },
}

/// The texts of a book's leaves (`(node id, content)`, ascending by node; a leaf without text is left out), read
/// from `content.db` and decompressed by the processor's threads.
///
/// # Errors
/// [`PassageError`] when reading fails or a text is damaged.
pub fn read_passages(conn: &Connection, book: i64) -> Result<Vec<(i64, String)>, PassageError> {
    let mut dicts: HashMap<u32, Vec<u8>> = HashMap::new();
    for row in conn
        .prepare_cached("SELECT bytes FROM _dict")?
        .query_map([], |r| r.get::<_, Vec<u8>>(0))?
    {
        let bytes = row?;
        dicts
            .entry(dictionary_id(&bytes).unwrap_or(0))
            .or_insert(bytes);
    }
    let stored: Vec<(i64, Vec<u8>)> = conn
        .prepare_cached(
            "SELECT id, content FROM node WHERE book_id = ?1 AND is_leaf = 1 AND content IS NOT NULL ORDER BY id",
        )?
        .query_map([book], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<Result<_, _>>()?;
    let decoded = shared(&stored, 2, |chunk| {
        let mut decoders: HashMap<u32, TextDecoder> = HashMap::new();
        chunk
            .iter()
            .map(|(node, blob)| {
                let text = |source| PassageError::Text {
                    node: *node,
                    source,
                };
                let id = frame_dictionary_id(blob).unwrap_or(0);
                let decoder = match decoders.entry(id) {
                    std::collections::hash_map::Entry::Occupied(e) => e.into_mut(),
                    std::collections::hash_map::Entry::Vacant(e) => {
                        let dict = dicts.get(&id).cloned().unwrap_or_default();
                        e.insert(TextDecoder::new(&Dictionary::from_bytes(dict)).map_err(text)?)
                    }
                };
                Ok((*node, decoder.decode(blob).map_err(text)?))
            })
            .collect::<Result<Vec<_>, PassageError>>()
    });
    let mut out = Vec::with_capacity(stored.len());
    for chunk in decoded {
        out.extend(chunk?);
    }
    Ok(out)
}

/// The forms of the book with the same letters.
#[derive(Debug)]
struct Group {
    letters: String,
    forms: Vec<TokenId>,
}

/// A book's passages cut into words, the words' forms, and what each form means to the search.
#[derive(Debug, Default)]
pub struct BookIndex {
    /// The node of each row (passage), ascending.
    nodes: Vec<i64>,
    /// The forms of the words of all the rows, row after row.
    words: Vec<TokenId>,
    /// `ends[r]`: the end of row `r`'s words in `words`.
    ends: Vec<u32>,
    /// The harakat of each form (`"<position>:<haraka>"`); its letters are its group's.
    forms: Vec<Vec<String>>,
    groups: Vec<Group>,
    by_letters: HashMap<String, u32>,
    /// The group of each token of the index whose letters the book has.
    main_groups: HashMap<TokenId, u32>,
    /// The groups whose letters are no token of the index, by the keys of their analyses.
    own_keys: HashMap<u32, Vec<u32>>,
}

/// The text of a passage with its markup taken out: a tag parts the words on either side, an entity is its
/// character.
pub(crate) fn plain(content: &str) -> String {
    let mut out = String::with_capacity(content.len());
    let mut rest = content;
    while let Some(at) = rest.find(['<', '&']) {
        out.push_str(&rest[..at]);
        let tail = &rest[at..];
        if tail.starts_with('<') {
            out.push(' ');
            rest = tail.find('>').map_or("", |end| &tail[end + 1..]);
            continue;
        }
        match entity(tail) {
            Some((c, bytes)) => {
                out.push(c);
                rest = &tail[bytes..];
            }
            None => {
                out.push('&');
                rest = &tail[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// The words of some passages: their forms numbered in the order first met, and each row's words.
#[derive(Default)]
struct Cut {
    forms: Vec<String>,
    words: Vec<u32>,
    ends: Vec<u32>,
}

fn cut(passages: &[(i64, String)]) -> Cut {
    let mut seen: HashMap<String, u32> = HashMap::new();
    let mut c = Cut::default();
    for (_, content) in passages {
        let text = plain(content);
        for w in lexical::text_words(&text) {
            let id = match seen.get(w) {
                Some(&id) => id,
                None => {
                    let id = u32::try_from(c.forms.len()).unwrap_or(u32::MAX);
                    seen.insert(w.to_owned(), id);
                    c.forms.push(w.to_owned());
                    id
                }
            };
            c.words.push(id);
        }
        c.ends
            .push(u32::try_from(c.words.len()).unwrap_or(u32::MAX));
    }
    c
}

/// The threads to share a build among.
fn threads() -> usize {
    std::thread::available_parallelism().map_or(1, std::num::NonZero::get)
}

/// What a group of letters means: the index's tokens of those letters, or the keys of its analyses.
enum Meaning {
    Tokens(Vec<TokenId>),
    Keys(Vec<u32>),
}

fn meaning<M: MorphIndex>(main: &M, letters: &str) -> Meaning {
    let tokens = main.exact_tokens(letters, &[]);
    if !tokens.is_empty() {
        return Meaning::Tokens(tokens);
    }
    let mut keys: Vec<u32> = main
        .analyses(letters)
        .iter()
        .flat_map(crate::search::query::all_keys)
        .collect();
    keys.sort_unstable();
    keys.dedup();
    Meaning::Keys(keys)
}

/// `f` over `items` in chunks, the answers in order: the processor's threads take the next chunk as each is done,
/// so a chunk slower than the others (more words for the analyser) holds up no thread.
/// `per_thread` chunks a thread, about: more balance the load, fewer make less to merge after.
fn shared<T: Sync, U: Send>(
    items: &[T],
    per_thread: usize,
    f: impl Fn(&[T]) -> U + Sync,
) -> Vec<U> {
    let workers = threads();
    let size = items.len().div_ceil(workers * per_thread).max(256);
    let chunks: Vec<&[T]> = items.chunks(size).collect();
    if chunks.len() <= 1 {
        return vec![f(items)];
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    let mut done: Vec<(usize, U)> = std::thread::scope(|s| {
        let (f, next, chunks) = (&f, &next, &chunks);
        let running: Vec<_> = (0..workers.min(chunks.len()))
            .map(|_| {
                s.spawn(move || {
                    let mut mine = Vec::new();
                    loop {
                        let at = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some(c) = chunks.get(at) else { break mine };
                        mine.push((at, f(c)));
                    }
                })
            })
            .collect();
        running
            .into_iter()
            .flat_map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
            .collect()
    });
    done.sort_unstable_by_key(|(at, _)| *at);
    done.into_iter().map(|(_, u)| u).collect()
}

impl BookIndex {
    /// Cuts the passages (`(node id, content)`, ascending by node) into words and gives each form its meaning from
    /// `main` (the search's index with its analyser). The work is shared among the processor's threads.
    #[must_use]
    pub fn build<M: MorphIndex + Sync>(main: &M, passages: &[(i64, String)]) -> Self {
        let mut ix = Self {
            nodes: passages.iter().map(|p| p.0).collect(),
            ..Self::default()
        };
        // the forms of every chunk numbered once for the book, in the order of the chunks
        let mut ids: HashMap<String, TokenId> = HashMap::new();
        let mut names: Vec<String> = Vec::new();
        for c in shared(passages, 2, cut) {
            let local: Vec<TokenId> = c
                .forms
                .into_iter()
                .map(|f| {
                    let next = u32::try_from(names.len()).unwrap_or(u32::MAX);
                    *ids.entry(f).or_insert_with_key(|f| {
                        names.push(f.clone());
                        next
                    })
                })
                .collect();
            let base = u32::try_from(ix.words.len()).unwrap_or(u32::MAX);
            ix.words.extend(c.words.iter().map(|&w| local[w as usize]));
            ix.ends.extend(c.ends.iter().map(|&e| base + e));
        }
        drop(ids);
        let split = shared(&names, 1, |ns| {
            ns.iter()
                .map(|n| {
                    let lm = lexical::letters_and_marks(n);
                    let marks = lm.mark_keys();
                    (lm.letters, marks)
                })
                .collect::<Vec<_>>()
        });
        drop(names);
        for (letters, marks) in split.into_iter().flatten() {
            let next = u32::try_from(ix.groups.len()).unwrap_or(u32::MAX);
            let group = *ix.by_letters.entry(letters).or_insert_with_key(|l| {
                ix.groups.push(Group {
                    letters: l.clone(),
                    forms: Vec::new(),
                });
                next
            });
            let id = u32::try_from(ix.forms.len()).unwrap_or(u32::MAX);
            ix.groups[group as usize].forms.push(id);
            ix.forms.push(marks);
        }
        let letters: Vec<&str> = ix.groups.iter().map(|g| g.letters.as_str()).collect();
        let meanings = shared(&letters, 8, |ls| {
            ls.iter().map(|l| meaning(main, l)).collect::<Vec<_>>()
        });
        for (g, m) in meanings.into_iter().flatten().enumerate() {
            let g = u32::try_from(g).unwrap_or(u32::MAX);
            match m {
                Meaning::Tokens(ts) => ix.main_groups.extend(ts.into_iter().map(|t| (t, g))),
                Meaning::Keys(ks) => {
                    for k in ks {
                        ix.own_keys.entry(k).or_default().push(g);
                    }
                }
            }
        }
        ix
    }

    /// How many passages it holds.
    #[must_use]
    pub fn passages(&self) -> usize {
        self.nodes.len()
    }

    /// How many words its passages have.
    #[must_use]
    pub fn word_count(&self) -> usize {
        self.words.len()
    }

    /// How many forms its words have.
    #[must_use]
    pub fn form_count(&self) -> usize {
        self.forms.len()
    }

    /// The nodes of the passages that match, ascending.
    ///
    /// # Errors
    /// As [`crate::search::query::search`]: no words, a bad pattern.
    pub fn search<M: MorphIndex>(
        &self,
        main: &M,
        spec: &Search<'_>,
    ) -> Result<Vec<i64>, SearchError> {
        let rows = crate::search::query::search(&Scan { book: self, main }, spec)?;
        Ok(self.nodes_of(rows))
    }

    /// The nodes of the passages that a search without these words leaves out
    /// ([`excluded`](crate::search::query::excluded)), ascending.
    ///
    /// # Errors
    /// As [`search`](Self::search).
    pub fn excluded<M: MorphIndex>(
        &self,
        main: &M,
        spec: &Search<'_>,
    ) -> Result<Vec<i64>, SearchError> {
        let rows = crate::search::query::excluded(&Scan { book: self, main }, spec)?;
        Ok(self.nodes_of(rows))
    }

    fn nodes_of(&self, rows: Vec<Row>) -> Vec<i64> {
        rows.into_iter()
            .filter_map(|r| self.nodes.get(r as usize).copied())
            .collect()
    }

    /// As [`search`](Self::search), the nearest first ([`nearest`](crate::search::nearest::nearest)): the nodes with
    /// their ranks.
    ///
    /// # Errors
    /// As [`search`](Self::search).
    pub fn nearest<M: MorphIndex>(
        &self,
        main: &M,
        spec: &Search<'_>,
    ) -> Result<Vec<(Rank, i64)>, SearchError> {
        let rows = nearest(&Scan { book: self, main }, spec, self.nodes.len())?;
        Ok(rows
            .into_iter()
            .filter_map(|(rank, r)| Some((rank, *self.nodes.get(r as usize)?)))
            .collect())
    }

    /// The words that `searches` match in each of `texts` ([`Marker`]): texts of this book.
    ///
    /// # Errors
    /// As [`search`](Self::search).
    pub fn marks<M: MorphIndex>(
        &self,
        main: &M,
        searches: &[Search<'_>],
        texts: &[&str],
    ) -> Result<Vec<Vec<Mark>>, SearchError> {
        let scan = Scan { book: self, main };
        let marker = Marker::new(&scan, searches)?;
        Ok(texts.iter().map(|t| marker.marks(t)).collect())
    }

    fn row(&self, r: usize) -> &[TokenId] {
        let start = r.checked_sub(1).map_or(0, |p| self.ends[p] as usize);
        &self.words[start..self.ends[r] as usize]
    }

    fn forms_of(&self, groups: impl IntoIterator<Item = u32>) -> Vec<TokenId> {
        let mut out: Vec<TokenId> = groups
            .into_iter()
            .flat_map(|g| self.groups[g as usize].forms.iter().copied())
            .collect();
        out.sort_unstable();
        out.dedup();
        out
    }
}

/// A book searched by the engine: its forms are the tokens, its passages the rows; the analyses of the query words
/// are the index's.
struct Scan<'a, M> {
    book: &'a BookIndex,
    main: &'a M,
}

impl<M: MorphIndex> Scan<'_, M> {
    /// The forms of a morphological key: those whose letters are a token of the index with that key, and those
    /// whose own analyses have it.
    fn key_forms(&self, key: u32) -> Vec<TokenId> {
        let b = self.book;
        let from_main = self
            .main
            .key_tokens(key)
            .iter()
            .filter_map(|t| b.main_groups.get(t).copied())
            .collect::<Vec<_>>();
        let own = b.own_keys.get(&key).into_iter().flatten().copied();
        b.forms_of(from_main.into_iter().chain(own))
    }

    /// The rows that hold one of the forms (a mark per form).
    fn rows_with(&self, wanted: &[bool]) -> Vec<Row> {
        (0..self.book.nodes.len())
            .filter(|&r| self.book.row(r).iter().any(|&f| wanted[f as usize]))
            .map(|r| u32::try_from(r).unwrap_or(u32::MAX))
            .collect()
    }
}

impl<M: MorphIndex> MorphIndex for Scan<'_, M> {
    fn exact_tokens(&self, letters: &str, marks: &[String]) -> Vec<TokenId> {
        let b = self.book;
        b.by_letters
            .get(letters)
            .map(|&g| &b.groups[g as usize].forms)
            .into_iter()
            .flatten()
            .copied()
            .filter(|&f| has_all(&b.forms[f as usize], marks))
            .collect()
    }

    fn written_tokens(&self, letters: &str, marks: &[String]) -> Vec<TokenId> {
        self.exact_tokens(letters, marks)
            .into_iter()
            .filter(|&f| self.book.forms[f as usize].len() == marks.len())
            .collect()
    }

    fn pattern_tokens(&self, patterns: &[WordPattern]) -> Vec<TokenId> {
        let b = self.book;
        let mut out: Vec<TokenId> =
            b.groups
                .iter()
                .flat_map(|g| {
                    let hit: Vec<&WordPattern> = patterns
                        .iter()
                        .filter(|p| p.regex.is_match(g.letters.as_bytes()))
                        .collect();
                    g.forms.iter().copied().filter(move |&f| {
                        hit.iter().any(|p| has_all(&b.forms[f as usize], &p.marks))
                    })
                })
                .collect();
        out.sort_unstable();
        out
    }

    fn key_tokens(&self, key: u32) -> Cow<'_, [TokenId]> {
        Cow::Owned(self.key_forms(key))
    }

    fn rows_of(&self, terms: &[Term]) -> Result<Vec<Row>, ReadError> {
        let mut wanted = vec![false; self.book.forms.len()];
        for t in terms {
            let forms = match *t {
                Term::Token(f) => vec![f],
                Term::Root(r) => self.key_forms(r),
                Term::Stem(r, m) => crate::search::index::intersect_sorted(
                    &self.key_forms(r),
                    &self.key_forms(crate::search::index::PATTERN_KEY + m),
                ),
            };
            for f in forms {
                if let Some(w) = wanted.get_mut(f as usize) {
                    *w = true;
                }
            }
        }
        Ok(self.rows_with(&wanted))
    }

    fn analyses(&self, word: &str) -> Vec<Analysis> {
        self.main.analyses(word)
    }

    fn phrase_rows(&self, candidates: &[Row], words: &[&[TokenId]]) -> Result<Vec<Row>, ReadError> {
        let n = words.len();
        Ok(candidates
            .iter()
            .copied()
            .filter(|&r| {
                let row = self.book.row(r as usize);
                row.len() >= n
                    && row.windows(n).any(|w| {
                        w.iter()
                            .zip(words)
                            .all(|(f, ts)| ts.binary_search(f).is_ok())
                    })
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::search::index::MemIndex;
    use crate::search::query::{Combine, Mode};
    use crate::search::testdata::toy;

    /// The toy index (كتب، كاتب، كتاب، في، البيت; root 10) and «مكتوب», a word it does not hold, analysed by the
    /// dictionary as root 10, pattern 9.
    fn main() -> MemIndex {
        let mut ix = toy();
        ix.analyses.insert(
            "مكتوب".into(),
            vec![Analysis {
                root: 10,
                mp: 9,
                feats: [0; 6],
            }],
        );
        ix
    }

    fn book(main: &MemIndex) -> BookIndex {
        BookIndex::build(
            main,
            &[
                (100, "<مسألة>قال الكاتب في البيت</مسألة>".into()),
                (101, "هذا كتاب &quot;مكتوب&quot; عندنا".into()),
                (102, "في<نه/>كتاب".into()),
                (103, "كَتب الرجل ثم كتب".into()),
                (104, "لا شيء هنا".into()),
            ],
        )
    }

    fn run(text: &str, mode: Mode, combine: Combine) -> Vec<i64> {
        let main = main();
        book(&main)
            .search(
                &main,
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
    fn exact_finds_the_passages_with_the_word_and_checks_its_harakat() {
        assert_eq!(run("كتاب", Mode::Exact, Combine::Any), [101, 102]);
        // a word of the book the index does not hold is found by its letters
        assert_eq!(run("مكتوب", Mode::Exact, Combine::Any), [101]);
        assert_eq!(run("الرجل", Mode::Exact, Combine::Any), [103]);
        // a haraka asked must be on the word: «كَتب» is in 103 only, «كتب» (none asked) in 103 too
        assert_eq!(run("كَتب", Mode::Exact, Combine::Any), [103]);
        assert_eq!(run("كُتب", Mode::Exact, Combine::Any), [0_i64; 0]);
        assert_eq!(run("كت*", Mode::Exact, Combine::Any), [101, 102, 103]);
        assert_eq!(run("غائب", Mode::Exact, Combine::Any), [0_i64; 0]);
    }

    #[test]
    fn root_and_stem_give_the_index_meaning_to_a_word_it_holds_and_the_dictionary_to_another() {
        // root كتب: كتاب and كتب (tokens of the index) and مكتوب (the dictionary's analysis); not «الكاتب»
        assert_eq!(run("كتب", Mode::Root, Combine::Any), [101, 102, 103]);
        // stem of كتاب (root 10, pattern 4): كتاب only
        assert_eq!(run("كتاب", Mode::Stem, Combine::Any), [101, 102]);
        assert_eq!(run("مكتوب", Mode::Stem, Combine::Any), [101]);
    }

    #[test]
    fn words_combine_and_a_phrase_is_consecutive_across_markup() {
        assert_eq!(run("البيت هنا", Mode::Exact, Combine::Any), [100, 104]);
        assert_eq!(run("في كتاب", Mode::Exact, Combine::All), [102]);
        assert_eq!(run("في البيت", Mode::Exact, Combine::Phrase), [100]);
        assert_eq!(run("البيت في", Mode::Exact, Combine::Phrase), [0_i64; 0]);
        // a tag parts two words: «في<نه/>كتاب» is «في كتاب»
        assert_eq!(run("في كتاب", Mode::Exact, Combine::Phrase), [102]);
        // an entity is its character, a separator here: «&quot;مكتوب&quot;» is the word مكتوب
        assert_eq!(run("كتاب مكتوب", Mode::Exact, Combine::Phrase), [101]);
        assert_eq!(run("quot", Mode::Exact, Combine::Any), [0_i64; 0]);
    }

    #[test]
    fn a_dash_or_a_question_mark_parts_the_words_as_in_the_index_of_the_texts() {
        let main = main();
        let ix = BookIndex::build(
            &main,
            &[(1, "في -كتاب".into()), (2, "في - البيت؟نعم".into())],
        );
        let run = |text| {
            let spec = Search {
                mode: Mode::Exact,
                text,
                combine: Combine::Phrase,
                misspell: false,
            };
            ix.search(&main, &spec).unwrap()
        };
        assert_eq!(run("في كتاب"), [1]);
        assert_eq!(run("في البيت"), [2]);
    }

    #[test]
    fn a_query_without_words_is_refused_and_an_empty_book_finds_nothing() {
        let main = main();
        let spec = |text| Search {
            mode: Mode::Exact,
            text,
            combine: Combine::Any,
            misspell: false,
        };
        assert_eq!(
            book(&main).search(&main, &spec(" ")),
            Err(SearchError::NoWords)
        );
        let empty = BookIndex::build(&main, &[]);
        assert_eq!(empty.passages(), 0);
        assert_eq!(empty.search(&main, &spec("كتاب")), Ok(vec![]));
    }

    #[test]
    fn the_build_shared_among_threads_gives_what_one_thread_gives() {
        let main = main();
        let many: Vec<(i64, String)> = (0..500)
            .map(|i| {
                (
                    i,
                    if i % 7 == 0 {
                        "في كتاب"
                    } else {
                        "كتب البيت"
                    }
                    .to_string(),
                )
            })
            .collect();
        let ix = BookIndex::build(&main, &many);
        assert_eq!(ix.passages(), 500);
        let found = ix
            .search(
                &main,
                &Search {
                    mode: Mode::Exact,
                    text: "في كتاب",
                    combine: Combine::Phrase,
                    misspell: false,
                },
            )
            .unwrap();
        assert_eq!(found, (0..500).filter(|i| i % 7 == 0).collect::<Vec<i64>>());
    }
}
