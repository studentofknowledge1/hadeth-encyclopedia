//! Search over the hadith texts: the four functions, any / all / phrase, misspelling variants, over the
//! Tantivy index, answered with rows of id, heading, book, edition number, part and page.
//!
//! The engine is in the submodules: the index of a tokenised column (`index`, `tantivy_index`, `compact`), the
//! handling of a query word (`lexical`) and the engine's four modes (`query`).

pub mod book;
pub mod compact;
pub mod index;
pub mod lead;
pub mod lexical;
pub mod marks;
pub mod nearest;
pub mod query;
pub mod tantivy_index;
#[doc(hidden)]
pub mod testdata;

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::path::Path;
use std::sync::{Arc, Mutex};

use self::book::{BookIndex, PassageError};
use self::index::{Analysis, MorphIndex, ReadError, Row, Term, TokenId, WordPattern};
pub use self::marks::Mark;
use self::marks::Marker;
pub use self::nearest::{Rank, Tier};
pub use self::query::{Combine, Mode};
use self::query::{Search, SearchError, excluded, search};
use self::tantivy_index::{IndexError, TantivyIndex};
use rusqlite::{Connection, params_from_iter};
use thiserror::Error;

use crate::content::{ContentDb, ContentError};
use crate::nodes::NodeText;

/// Why a search cannot run.
#[derive(Debug, Error)]
pub enum SearchServiceError {
    #[error(transparent)]
    Content(#[from] ContentError),
    #[error("sqlite: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("index: {0}")]
    Index(#[from] IndexError),
    #[error("query: {0}")]
    Query(#[from] SearchError),
    #[error("a book's texts: {0}")]
    Passages(#[from] PassageError),
    #[error(
        "the index has {index} documents but content.db has {db} hadith paragraphs: they do not belong together"
    )]
    Mismatch { index: u64, db: u64 },
}

/// What to search for.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SearchRequest {
    pub mode: Mode,
    pub combine: Combine,
    pub misspell: bool,
    pub text: String,
    /// Only these books (`None`: all the books of the index, the hadith books). A book the index does not hold (a
    /// service book) is searched in its own texts ([`SearchService::find_in`]).
    pub book_ids: Option<Vec<i64>>,
}

impl SearchRequest {
    /// What the engine is asked.
    fn spec(&self) -> Search<'_> {
        Search {
            mode: self.mode,
            text: &self.text,
            combine: self.combine,
            misspell: self.misspell,
        }
    }

    /// The same words without their vowel signs; `None` when they have none, or when the mode does not ask for the signs.
    #[must_use]
    pub fn without_signs(&self) -> Option<Self> {
        if self.mode != Mode::Exact {
            return None;
        }
        lexical::without_signs(&self.text).map(|text| Self {
            text,
            ..self.clone()
        })
    }

    /// The same words without what opens them and names nothing («حديث عن»); `None` when nothing does, or when the words
    /// are not asked together: then each was chosen.
    #[must_use]
    pub fn without_lead(&self) -> Option<Self> {
        if !matches!(self.combine, Combine::Nearest | Combine::Phrase) {
            return None;
        }
        lead::without_lead(&self.text).map(|text| Self {
            text,
            ..self.clone()
        })
    }

    fn books(&self) -> Option<HashSet<i64>> {
        self.book_ids.as_ref().map(|b| b.iter().copied().collect())
    }
}

/// One result, with the fields the list of results shows.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
#[schema(as = SearchHit)]
pub struct Hit {
    pub node_id: i64,
    pub book_id: i64,
    pub book_title: String,
    pub heading: Option<String>,
    pub numbering_print1: Option<String>,
    pub part_num: Option<i64>,
    pub page_num: Option<i64>,
}

/// The ids of the leaf paragraphs found, in the engine's order (id order), or the nearest first
/// ([`Combine::Nearest`]); [`hits`] reads a page of them.
#[derive(Debug, Default)]
pub struct SearchResult {
    pub ids: Vec<i64>,
    /// How many ids each tier of a nearest search has, in their order (empty for the other combinations).
    pub tiers: Vec<TierCount>,
    /// The texts asked that were not found with their vowel signs and were searched without them
    /// ([`SearchRequest::without_signs`]).
    pub unsigned: Vec<String>,
    /// The words searched in place of those asked, which are in no text with what opens them
    /// ([`SearchRequest::without_lead`]).
    pub searched: Option<String>,
}

/// How many of the texts found are in a tier of the nearest search.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
#[schema(as = SearchTier)]
pub struct TierCount {
    pub tier: Tier,
    pub count: usize,
}

impl SearchResult {
    /// Ids in their own order, without tiers.
    #[must_use]
    pub fn unranked(ids: Vec<i64>) -> Self {
        Self {
            ids,
            ..Self::default()
        }
    }

    /// The ids found by a nearest search, put in the order of their ranks; every tier is counted, an empty one too.
    fn ranked(mut found: Vec<(Rank, i64)>) -> Self {
        found.sort_unstable();
        let count = |tier| {
            let count = found.iter().filter(|(r, _)| r.tier == tier).count();
            TierCount { tier, count }
        };
        Self {
            tiers: [Tier::Phrase, Tier::All, Tier::Some].map(count).to_vec(),
            ids: found.into_iter().map(|(_, id)| id).collect(),
            unsigned: Vec::new(),
            searched: None,
        }
    }

    /// Whether what was asked is in no text: nothing found, or by a nearest search only some of its words, or all of them
    /// apart.
    #[must_use]
    pub fn is_absent(&self) -> bool {
        self.tiers
            .first()
            .map_or(self.ids.is_empty(), |t| t.count == 0)
    }

    /// Keeps only the ids another criterion holds for, in their order, and counts the tiers again.
    pub fn retain(&mut self, keep: impl Fn(i64) -> bool) {
        let mut from = 0;
        for t in &mut self.tiers {
            let ids = &self.ids[from..from + t.count];
            from += t.count;
            t.count = ids.iter().filter(|&&id| keep(id)).count();
        }
        self.ids.retain(|&id| keep(id));
    }
}

/// A search index with the paragraphs of the `content.db` it was built from. It holds no connection (the result
/// fields are read by [`hits`] on the caller's), so it is `Sync`: searches can run side by side.
#[derive(Debug)]
pub struct SearchService {
    index: TantivyIndex,
    /// `(node id, is_leaf, book id)` of every hadith paragraph, by index row.
    rows: Vec<(i64, bool, i64)>,
    /// The analyser of words outside the corpus, loaded when the first service opens (in the background, with the
    /// index) and kept for the process ([`Model::shipped`](crate::morph::Model::shipped)).
    morph: &'static crate::morph::Model,
    /// The books the index holds.
    indexed: HashSet<i64>,
    /// The books searched last that the index does not hold, read into memory ([`BOOKS_KEPT`]), the latest first.
    books: Mutex<VecDeque<(i64, Arc<BookIndex>)>>,
}

/// How many books outside the index are kept read: a book is searched again and again (the pages of its results, the
/// next words), and the largest takes about 50 MB.
pub const BOOKS_KEPT: usize = 3;

/// The index, with the word analyser (`morph`) answering for a query word that is not in the corpus and has no
/// analysis in the dictionary. A corpus word keeps the index's analyses, or none.
struct WithMorph<'a> {
    index: &'a TantivyIndex,
    morph: &'a crate::morph::Model,
}

impl MorphIndex for WithMorph<'_> {
    fn exact_tokens(&self, letters: &str, marks: &[String]) -> Vec<TokenId> {
        self.index.exact_tokens(letters, marks)
    }

    fn written_tokens(&self, letters: &str, marks: &[String]) -> Vec<TokenId> {
        self.index.written_tokens(letters, marks)
    }

    fn pattern_tokens(&self, patterns: &[WordPattern]) -> Vec<TokenId> {
        self.index.pattern_tokens(patterns)
    }

    fn key_tokens(&self, key: u32) -> std::borrow::Cow<'_, [TokenId]> {
        self.index.key_tokens(key)
    }

    fn rows_of(&self, terms: &[Term]) -> Result<Vec<Row>, ReadError> {
        self.index.rows_of(terms)
    }

    /// The dictionary's analyses of the word as typed, else of its bare letters (a vocalisation the dictionary does
    /// not have); none for a corpus word (its letters are a token); the analyser's for any other word.
    fn analyses(&self, word: &str) -> Vec<Analysis> {
        let known = self.index.analyses(word);
        if !known.is_empty() {
            return known;
        }
        let letters = lexical::letters_and_marks(word).letters;
        if letters != word {
            let bare = self.index.analyses(&letters);
            if !bare.is_empty() {
                return bare;
            }
        }
        if !self.index.exact_tokens(&letters, &[]).is_empty() {
            return Vec::new();
        }
        self.morph.analyse(word)
    }

    fn phrase_rows(&self, candidates: &[Row], words: &[&[TokenId]]) -> Result<Vec<Row>, ReadError> {
        self.index.phrase_rows(candidates, words)
    }
}

impl SearchService {
    /// Opens the index folder beside a content.db (`conn`: read once, for the paragraphs of the index rows).
    ///
    /// # Errors
    /// A [`SearchServiceError`] when either cannot be read or they do not match.
    pub fn open(conn: &Connection, index_dir: &Path) -> Result<Self, SearchServiceError> {
        let index = TantivyIndex::open(index_dir)?;
        let rows: Vec<(i64, bool, i64)> = {
            let mut stmt = conn.prepare(
                "SELECT n.id, n.is_leaf, n.book_id FROM hadith h JOIN node n ON n.id = h.node_id ORDER BY n.id",
            )?;
            let it =
                stmt.query_map([], |r| Ok((r.get(0)?, r.get::<_, i64>(1)? != 0, r.get(2)?)))?;
            it.collect::<Result<_, _>>()?
        };
        let docs = u64::from(index.doc_count());
        if docs != rows.len() as u64 {
            return Err(SearchServiceError::Mismatch {
                index: docs,
                db: rows.len() as u64,
            });
        }
        Ok(Self {
            indexed: rows.iter().map(|r| r.2).collect(),
            index,
            rows,
            morph: crate::morph::Model::shipped(),
            books: Mutex::new(VecDeque::new()),
        })
    }

    /// How many books a search of `book_ids` looks in (`None`: those the index holds).
    #[must_use]
    pub fn books_in(&self, book_ids: Option<&[i64]>) -> usize {
        book_ids.map_or(self.indexed.len(), |b| {
            b.iter().collect::<HashSet<_>>().len()
        })
    }

    fn with_morph(&self) -> WithMorph<'_> {
        WithMorph {
            index: &self.index,
            morph: self.morph,
        }
    }

    /// As [`find`](Self::find), and a book the index does not hold (a service book) named in `book_ids` is searched
    /// in its texts, read from `conn` when it is first searched ([`BookIndex`]): about 0.5 s for the largest, then a
    /// few ms a search. The ids of all the books asked, in id order (or the nearest first, all the books together).
    ///
    /// # Errors
    /// As [`find`](Self::find); [`SearchServiceError::Passages`] when a book's texts cannot be read.
    pub fn find_in(
        &self,
        conn: &Connection,
        req: &SearchRequest,
    ) -> Result<SearchResult, SearchServiceError> {
        if req.combine != Combine::Nearest {
            return self.matching_in(conn, req).map(SearchResult::unranked);
        }
        let (held, others) = self.held_and_others(req);
        let mut found = held.map_or(Ok(Vec::new()), |r| self.nearest(&r))?;
        for b in others {
            let book = self.book(conn, b)?;
            found.extend(book.nearest(&self.with_morph(), &req.spec())?);
        }
        Ok(SearchResult::ranked(found))
    }

    /// The ids of [`find_in`](Self::find_in) in id order, as one criterion among others: it narrows, so
    /// [`Combine::Nearest`] means all its words.
    ///
    /// # Errors
    /// As [`find_in`](Self::find_in).
    pub fn matching_in(
        &self,
        conn: &Connection,
        req: &SearchRequest,
    ) -> Result<Vec<i64>, SearchServiceError> {
        let (held, others) = self.held_and_others(req);
        let mut ids = held.map_or(Ok(Vec::new()), |r| self.matching(&r))?;
        for b in &others {
            let book = self.book(conn, *b)?;
            ids.extend(book.search(&self.with_morph(), &req.spec())?);
        }
        if !others.is_empty() {
            ids.sort_unstable();
        }
        Ok(ids)
    }

    /// The ids that a search without the words of `req` leaves out, in id order: those of
    /// [`matching_in`](Self::matching_in), a misspelling forgiven more narrowly ([`excluded`]).
    ///
    /// # Errors
    /// As [`find_in`](Self::find_in).
    pub fn excluded_in(
        &self,
        conn: &Connection,
        req: &SearchRequest,
    ) -> Result<Vec<i64>, SearchServiceError> {
        let (held, others) = self.held_and_others(req);
        let mut ids = match held {
            Some(r) => self.leaves(&r, excluded(&self.with_morph(), &r.spec())?),
            None => Vec::new(),
        };
        for b in &others {
            let book = self.book(conn, *b)?;
            ids.extend(book.excluded(&self.with_morph(), &req.spec())?);
        }
        if !others.is_empty() {
            ids.sort_unstable();
        }
        Ok(ids)
    }

    /// The words that a search matched in some texts, by their places in them ([`Mark`]): `criteria` are its text and
    /// its other criteria's, all on the same books; the answer is in the order of `texts`. A text need not be one the
    /// search found: the words it has of those asked are marked in it all the same.
    ///
    /// # Errors
    /// As [`find_in`](Self::find_in).
    pub fn marks(
        &self,
        conn: &Connection,
        criteria: &[SearchRequest],
        texts: &[NodeText],
    ) -> Result<Vec<Vec<Mark>>, SearchServiceError> {
        let main = self.with_morph();
        let searches: Vec<Search<'_>> = criteria.iter().map(SearchRequest::spec).collect();
        let asked = |book: i64| {
            let books = criteria.first().and_then(|c| c.book_ids.as_ref());
            books.is_some_and(|b| b.contains(&book))
        };
        fn content(t: &NodeText) -> &str {
            t.content.as_deref().unwrap_or_default()
        }
        let mut out = vec![Vec::new(); texts.len()];
        let marker = Marker::new(&main, &searches)?;
        let mut others: BTreeMap<i64, Vec<usize>> = BTreeMap::new();
        for (i, t) in texts.iter().enumerate() {
            if self.indexed.contains(&t.card.book_id) {
                out[i] = marker.marks(content(t));
            } else {
                others.entry(t.card.book_id).or_default().push(i);
            }
        }
        for (id, places) in others {
            // the book as it was searched; one that was not is not read for it, its texts mean the same alone
            let book = if asked(id) {
                self.book(conn, id)?
            } else {
                let passages: Vec<(i64, String)> = places
                    .iter()
                    .map(|&i| (texts[i].card.id, content(&texts[i]).to_owned()))
                    .collect();
                Arc::new(BookIndex::build(&main, &passages))
            };
            let contents: Vec<&str> = places.iter().map(|&i| content(&texts[i])).collect();
            for (&i, marks) in places.iter().zip(book.marks(&main, &searches, &contents)?) {
                out[i] = marks;
            }
        }
        Ok(out)
    }

    /// A request parted: what the index answers (`None`: nothing), and the books asked that it does not hold.
    fn held_and_others(&self, req: &SearchRequest) -> (Option<SearchRequest>, Vec<i64>) {
        let Some(books) = &req.book_ids else {
            return (Some(req.clone()), Vec::new());
        };
        let (held, mut others): (Vec<i64>, Vec<i64>) =
            books.iter().partition(|b| self.indexed.contains(b));
        if others.is_empty() {
            return (Some(req.clone()), others);
        }
        others.sort_unstable();
        others.dedup();
        let held = (!held.is_empty()).then(|| SearchRequest {
            book_ids: Some(held),
            ..req.clone()
        });
        (held, others)
    }

    /// A book outside the index, read into memory: the one kept, or read now (and kept, the oldest let go).
    fn book(&self, conn: &Connection, id: i64) -> Result<Arc<BookIndex>, SearchServiceError> {
        let kept = |books: &mut VecDeque<(i64, Arc<BookIndex>)>| {
            let at = books.iter().position(|(b, _)| *b == id)?;
            let found = books.remove(at)?;
            books.push_front(found.clone());
            Some(found.1)
        };
        if let Some(b) = kept(&mut self.books.lock().unwrap_or_else(|p| p.into_inner())) {
            return Ok(b);
        }
        // read without the lock: a search of a book kept is not held up meanwhile
        let built = Arc::new(BookIndex::build(
            &self.with_morph(),
            &book::read_passages(conn, id)?,
        ));
        let mut books = self.books.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(b) = kept(&mut books) {
            return Ok(b);
        }
        books.push_front((id, built.clone()));
        books.truncate(BOOKS_KEPT);
        Ok(built)
    }

    /// The nearest texts first ([`nearest`](nearest::nearest)): the leaf paragraphs of the books asked with their ranks.
    fn nearest(&self, req: &SearchRequest) -> Result<Vec<(Rank, i64)>, SearchServiceError> {
        let found = nearest::nearest(&self.with_morph(), &req.spec(), self.rows.len())?;
        let books = req.books();
        Ok(found
            .into_iter()
            .filter_map(|(rank, r)| Some((rank, self.rows.get(r as usize)?)))
            .filter(|(_, (_, leaf, book))| *leaf && books.as_ref().is_none_or(|b| b.contains(book)))
            .map(|(rank, (id, _, _))| (rank, *id))
            .collect())
    }

    /// The ids of the leaf paragraphs that match, in id order (the nearest first for [`Combine::Nearest`]).
    ///
    /// # Errors
    /// [`SearchServiceError::Query`] for a query without words, a bad wildcard pattern or an index that cannot be
    /// read.
    pub fn find(&self, req: &SearchRequest) -> Result<SearchResult, SearchServiceError> {
        if req.combine == Combine::Nearest {
            return Ok(SearchResult::ranked(self.nearest(req)?));
        }
        self.matching(req).map(SearchResult::unranked)
    }

    /// The leaf paragraphs that match, in id order ([`search`]).
    fn matching(&self, req: &SearchRequest) -> Result<Vec<i64>, SearchServiceError> {
        Ok(self.leaves(req, search(&self.with_morph(), &req.spec())?))
    }

    /// The leaf paragraphs of the books asked among some rows of the index, in their order.
    fn leaves(&self, req: &SearchRequest, rows: Vec<Row>) -> Vec<i64> {
        let books = req.books();
        rows.into_iter()
            .filter_map(|r| self.rows.get(r as usize))
            .filter(|(_, leaf, book)| *leaf && books.as_ref().is_none_or(|b| b.contains(book)))
            .map(|(id, _, _)| *id)
            .collect()
    }

    /// Of an ascending list of node ids (a topic's texts, a narrator's hadiths), those [`find`](Self::find) could
    /// give for `book_ids`: leaf hadith paragraphs of those books (`None`: all), ascending. A bisection of the index's
    /// rows each (260,305 ids of the root topic: a few ms).
    #[must_use]
    pub fn searchable(&self, ids: &[i64], book_ids: Option<&[i64]>) -> Vec<i64> {
        let books: Option<HashSet<i64>> = book_ids.map(|b| b.iter().copied().collect());
        ids.iter()
            .copied()
            .filter(|id| {
                self.rows
                    .binary_search_by_key(id, |(node, _, _)| *node)
                    .ok()
                    .and_then(|at| self.rows.get(at))
                    .is_some_and(|(_, leaf, book)| {
                        *leaf && books.as_ref().is_none_or(|b| b.contains(book))
                    })
            })
            .collect()
    }
}

/// Ids per statement of [`hits`]: far under SQLite's limit of bound variables, whatever the page asked.
const HITS_PER_QUERY: usize = 500;

/// The result-list fields of some of the found paragraphs, in the order of `ids` (an unknown id is skipped).
///
/// # Errors
/// [`SearchServiceError::Sqlite`] when reading fails.
pub fn hits(conn: &Connection, ids: &[i64]) -> Result<Vec<Hit>, SearchServiceError> {
    let mut by_id = HashMap::with_capacity(ids.len());
    for chunk in ids.chunks(HITS_PER_QUERY) {
        let marks = vec!["?"; chunk.len()].join(",");
        let sql = format!(
            "SELECT n.id, n.book_id, b.title, t(n.tarf), h.numbering_print1, n.part_num, n.page_num
             FROM node n JOIN book b ON b.id = n.book_id LEFT JOIN hadith h ON h.node_id = n.id
             WHERE n.id IN ({marks})"
        );
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(params_from_iter(chunk.iter()), |r| {
            Ok(Hit {
                node_id: r.get(0)?,
                book_id: r.get(1)?,
                book_title: r.get(2)?,
                heading: r.get(3)?,
                numbering_print1: r.get(4)?,
                part_num: r.get(5)?,
                page_num: r.get(6)?,
            })
        })?;
        for h in rows {
            let h = h?;
            by_id.insert(h.node_id, h);
        }
    }
    Ok(ids.iter().filter_map(|i| by_id.remove(i)).collect())
}

/// Opens `content.db` and its index in one call (the connection is closed once the paragraphs are read).
///
/// # Errors
/// A [`SearchServiceError`] when either cannot be opened.
pub fn open(content_db: &Path, index_dir: &Path) -> Result<SearchService, SearchServiceError> {
    SearchService::open(ContentDb::open(content_db)?.connection(), index_dir)
}
