//! The search index of the app: the engine's lists in a Tantivy index, plus the word dictionary.
//!
//! One document per row of the column. Fields: `tok`, `root`, `stem` (a term per list that holds the row,
//! documents only) and `seq` (the token ids of the row at their word positions, for phrase search). The
//! dictionary (tokens, the token sets of the morphological keys, the analyses of query words) sits beside it
//! in `dict.bin.zst` (bincode, zstd: shipped) and `dict.bin` (the same arrays, written once by
//! [`TantivyIndex::prepare`] at the first start and read without decoding).
//!
//! The index of the app is built once and shipped (`data/index`); [`build`] makes small indexes for the tests.

use std::fs;
use std::path::Path;

use bincode::Options as _;
use tantivy::collector::{Collector, SegmentCollector};
use tantivy::directory::MmapDirectory;
use tantivy::query::TermSetQuery;
use tantivy::schema::{
    Field, IndexRecordOption, NumericOptions, Schema, TextFieldIndexing, TextOptions,
};
use tantivy::tokenizer::{PreTokenizedString, Token};
use tantivy::{
    DocId, DocSet, Index, IndexReader, IndexWriter, Score, SegmentOrdinal, SegmentReader,
    TantivyDocument, Term as TTerm,
};
use thiserror::Error;

use crate::search::compact::{CompactDict, DictArrays};
use crate::search::index::{
    Analysis, MemIndex, MorphIndex, ReadError, Row, Term, TokenId, WordPattern, union_sorted,
};

/// Errors of building or opening the index.
#[derive(Debug, Error)]
pub enum IndexError {
    /// The index library failed.
    #[error("index: {0}")]
    Tantivy(#[from] tantivy::TantivyError),
    /// A file could not be read or written.
    #[error("file: {0}")]
    Io(#[from] std::io::Error),
    /// The dictionary file is damaged.
    #[error("dictionary: {0}")]
    Dictionary(#[from] bincode::Error),
    /// The index does not have one segment with one document per row.
    #[error("index layout: {0}")]
    Layout(String),
}

struct Fields {
    tok: Field,
    root: Field,
    stem: Field,
    seq: Field,
}

fn schema() -> (Schema, Fields) {
    let mut sb = Schema::builder();
    let num = NumericOptions::default().set_indexed();
    let tok = sb.add_u64_field("tok", num.clone());
    let root = sb.add_u64_field("root", num.clone());
    let stem = sb.add_u64_field("stem", num);
    let seq = sb.add_text_field(
        "seq",
        TextOptions::default().set_indexing_options(
            TextFieldIndexing::default()
                .set_tokenizer("raw")
                .set_index_option(IndexRecordOption::WithFreqsAndPositions),
        ),
    );
    (
        sb.build(),
        Fields {
            tok,
            root,
            stem,
            seq,
        },
    )
}

fn stem_key(root: u32, mp: u32) -> u64 {
    (u64::from(mp) << 32) | u64::from(root)
}

/// Builds the index of `src` (`docs` documents: row ids `0..docs`) in `dir` (test support: the app's index is
/// shipped).
///
/// # Errors
/// [`IndexError`] when writing fails or the result is not one segment of `docs` documents.
pub fn build(dir: &Path, src: &MemIndex, docs: u32) -> Result<(), IndexError> {
    fs::create_dir_all(dir)?;
    let (schema, f) = schema();
    // invert the lists: the terms of every row
    let mut per_row: Vec<Vec<(Field, u64)>> = vec![Vec::new(); docs as usize];
    for (t, rows) in &src.token_rows {
        for &r in rows {
            per_row[r as usize].push((f.tok, u64::from(*t)));
        }
    }
    for (root, rows) in &src.root_rows {
        for &r in rows {
            per_row[r as usize].push((f.root, u64::from(*root)));
        }
    }
    for ((root, mp), rows) in &src.stem_rows {
        for &r in rows {
            per_row[r as usize].push((f.stem, stem_key(*root, *mp)));
        }
    }
    let index = Index::create_in_dir(dir, schema)?;
    let mut writer: IndexWriter = index.writer_with_num_threads(1, 1_000_000_000)?;
    for (row, terms) in per_row.iter().enumerate() {
        let mut doc = TantivyDocument::default();
        for (field, t) in terms {
            doc.add_u64(*field, *t);
        }
        if let Some(rt) = u32::try_from(row).ok().and_then(|r| src.row_tokens.get(&r)) {
            let mut occ: Vec<(i32, TokenId)> = Vec::new();
            let mut start = 0usize;
            for (k, &tok) in rt.token_ids.iter().enumerate() {
                let end = rt.ends[k] as usize;
                occ.extend(rt.positions[start..end].iter().map(|&p| (p, tok)));
                start = end;
            }
            occ.sort_unstable();
            let tokens = occ
                .iter()
                .enumerate()
                .map(|(i, (p, t))| Token {
                    offset_from: i,
                    offset_to: i + 1,
                    position: usize::try_from(*p).unwrap_or(0),
                    text: t.to_string(),
                    position_length: 1,
                })
                .collect();
            doc.add_pre_tokenized_text(
                f.seq,
                PreTokenizedString {
                    text: String::new(),
                    tokens,
                },
            );
        }
        writer.add_document(doc)?;
    }
    writer.commit()?;
    let ids = index.searchable_segment_ids()?;
    if ids.len() > 1 {
        writer.merge(&ids).wait()?;
    }
    writer.wait_merging_threads()?;
    let raw = bincode::DefaultOptions::new()
        .with_varint_encoding()
        .serialize(&DictArrays::from_mem(src))?;
    fs::write(dir.join(DICT), zstd::encode_all(raw.as_slice(), 19)?)?;
    let reader = index.reader()?;
    let searcher = reader.searcher();
    if searcher.segment_readers().len() != 1 || searcher.num_docs() != u64::from(docs) {
        return Err(IndexError::Layout(format!(
            "{} segments, {} documents, expected 1 and {docs}",
            searcher.segment_readers().len(),
            searcher.num_docs()
        )));
    }
    Ok(())
}

/// Collects the doc ids of the matches in order, without scoring.
struct DocIds;
struct DocIdsSegment(Vec<u32>);

impl SegmentCollector for DocIdsSegment {
    type Fruit = Vec<u32>;
    fn collect(&mut self, doc: DocId, _score: Score) {
        self.0.push(doc);
    }
    fn harvest(self) -> Vec<u32> {
        self.0
    }
}

impl Collector for DocIds {
    type Fruit = Vec<u32>;
    type Child = DocIdsSegment;
    fn for_segment(
        &self,
        _o: SegmentOrdinal,
        _r: &SegmentReader,
    ) -> tantivy::Result<DocIdsSegment> {
        Ok(DocIdsSegment(Vec::new()))
    }
    fn requires_scoring(&self) -> bool {
        false
    }
    fn merge_fruits(&self, f: Vec<Vec<u32>>) -> tantivy::Result<Vec<u32>> {
        Ok(f.into_iter().flatten().collect())
    }
}

/// An opened index.
pub struct TantivyIndex {
    reader: IndexReader,
    f: Fields,
    dict: CompactDict,
}

impl std::fmt::Debug for TantivyIndex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("TantivyIndex")
    }
}

/// The shipped dictionary file of an index folder.
pub const DICT: &str = "dict.bin.zst";
/// The dictionary as [`TantivyIndex::prepare`] writes it at the first start.
pub const DICT_RAW: &str = "dict.bin";

fn read_shipped_dict(dir: &Path) -> Result<DictArrays, IndexError> {
    Ok(bincode::DefaultOptions::new()
        .with_varint_encoding()
        .deserialize_from(zstd::Decoder::new(fs::File::open(dir.join(DICT))?)?)?)
}

/// What a `dict.bin` is made from: the length of `dict.bin.zst` and the id of the index's segment. A `dict.bin` left
/// from another index or dictionary does not carry them, so it is not read.
fn dict_source(dir: &Path, reader: &IndexReader) -> Result<Vec<u8>, IndexError> {
    let zst = fs::metadata(dir.join(DICT))?.len();
    let searcher = reader.searcher();
    let segment = searcher
        .segment_readers()
        .first()
        .map(|s| s.segment_id().uuid_string())
        .unwrap_or_default();
    Ok(format!("{zst}:{segment}").into_bytes())
}

fn one_segment(dir: &Path) -> Result<IndexReader, IndexError> {
    let index = Index::open(MmapDirectory::open(dir).map_err(tantivy::TantivyError::from)?)?;
    let reader = index.reader()?;
    if reader.searcher().segment_readers().len() != 1 {
        return Err(IndexError::Layout("the index must have one segment".into()));
    }
    Ok(reader)
}

/// The prepared dictionary, mapped from `dict.bin` (see [`CompactDict::open`]).
fn read_prepared(path: &Path, source: &[u8]) -> std::io::Result<CompactDict> {
    CompactDict::open(&fs::File::open(path)?, source)
}

impl TantivyIndex {
    /// Opens the index built in `dir`. The dictionary is read from `dict.bin` when it is sound and made from this
    /// index's `dict.bin.zst`; otherwise (missing, damaged, stale) from `dict.bin.zst`, which takes about 3.5 s more.
    ///
    /// # Errors
    /// [`IndexError`] when the index or `dict.bin.zst` is missing or damaged.
    pub fn open(dir: &Path) -> Result<Self, IndexError> {
        let (_, f) = schema();
        let reader = one_segment(dir)?;
        let source = dict_source(dir, &reader)?;
        let raw = dir.join(DICT_RAW);
        let dict = match raw.is_file().then(|| read_prepared(&raw, &source)) {
            Some(Ok(d)) => d,
            _ => CompactDict::from_arrays(&read_shipped_dict(dir)?)?,
        };
        Ok(Self { reader, f, dict })
    }

    /// Whether `dir` has a `dict.bin` of this layout made from its index and `dict.bin.zst` (only its header is
    /// read): [`TantivyIndex::open`] then reads it instead of decoding `dict.bin.zst`.
    #[must_use]
    pub fn is_prepared(dir: &Path) -> bool {
        let header = || -> Result<bool, IndexError> {
            let source = dict_source(dir, &one_segment(dir)?)?;
            let file = fs::File::open(dir.join(DICT_RAW))?;
            let len = file.metadata()?.len();
            Ok(CompactDict::raw_source(&mut std::io::BufReader::new(file), len)? == source)
        };
        header().unwrap_or(false)
    }

    /// Writes `dict.bin`, the dictionary in the form [`TantivyIndex::open`] reads without decoding (about 3.5 s less
    /// at every start), marked with what it is made from. Made once, at the first start; written to a temporary file,
    /// made read-only and renamed, so a half-written file is never read, and the file [`TantivyIndex::open`] maps is
    /// never written again (a new one replaces it under its name: see `talib_mapped`).
    ///
    /// # Errors
    /// [`IndexError`] when the index or `dict.bin.zst` is missing or damaged or the file cannot be written.
    pub fn prepare(dir: &Path) -> Result<(), IndexError> {
        let source = dict_source(dir, &one_segment(dir)?)?;
        let dict = read_shipped_dict(dir)?;
        let tmp = dir.join(format!("{DICT_RAW}.tmp"));
        // one left read-only by an interrupted run could not be opened for writing
        match fs::remove_file(&tmp) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.into()),
            _ => {}
        }
        let mut w = std::io::BufWriter::new(fs::File::create(&tmp)?);
        dict.write_raw(&mut w, &source)?;
        w.into_inner()
            .map_err(std::io::IntoInnerError::into_error)?
            .sync_all()?;
        talib_mapped::seal(&tmp)?;
        fs::rename(tmp, dir.join(DICT_RAW))?;
        Ok(())
    }

    /// Number of documents (rows of the indexed column).
    #[must_use]
    pub fn doc_count(&self) -> u32 {
        self.reader
            .searcher()
            .num_docs()
            .try_into()
            .unwrap_or(u32::MAX)
    }

    /// Number of tokens in the dictionary.
    #[must_use]
    pub fn token_count(&self) -> usize {
        self.dict.token_count()
    }

    fn term(&self, t: Term) -> (Field, TTerm) {
        match t {
            Term::Token(t) => (self.f.tok, TTerm::from_field_u64(self.f.tok, u64::from(t))),
            Term::Root(r) => (
                self.f.root,
                TTerm::from_field_u64(self.f.root, u64::from(r)),
            ),
            Term::Stem(r, m) => (
                self.f.stem,
                TTerm::from_field_u64(self.f.stem, stem_key(r, m)),
            ),
        }
    }
}

fn read_error(e: impl std::fmt::Display) -> ReadError {
    ReadError(e.to_string())
}

/// The positions of word `i` in the candidate rows, as `(row << 32) | (position - i)`: the start a phrase would have.
/// The postings of each token and the candidates are walked together, each jumping to the other (no scan of every
/// candidate per token).
fn phrase_starts(
    inv: &tantivy::InvertedIndexReader,
    field: Field,
    candidates: &[Row],
    tokens: &[TokenId],
    i: u32,
) -> Result<Vec<u64>, ReadError> {
    use tantivy::postings::Postings;
    let mut out = Vec::new();
    let mut buf: Vec<u32> = Vec::new();
    for &tok in tokens {
        let term = TTerm::from_field_text(field, &tok.to_string());
        let Some(mut postings) = inv
            .read_postings(&term, IndexRecordOption::WithFreqsAndPositions)
            .map_err(read_error)?
        else {
            continue; // a token of no row
        };
        let mut j = 0usize;
        let mut doc = postings.doc();
        while doc != tantivy::TERMINATED {
            j += candidates[j..].partition_point(|&c| c < doc);
            let Some(&row) = candidates.get(j) else { break };
            if row > doc {
                doc = postings.seek(row);
                continue;
            }
            postings.positions(&mut buf);
            let at = u64::from(row) << 32;
            out.extend(
                buf.iter()
                    .filter_map(|&p| p.checked_sub(i))
                    .map(|start| at | u64::from(start)),
            );
            j += 1;
            doc = postings.advance();
        }
    }
    out.sort_unstable();
    out.dedup();
    Ok(out)
}

impl MorphIndex for TantivyIndex {
    fn exact_tokens(&self, letters: &str, marks: &[String]) -> Vec<TokenId> {
        self.dict.exact_tokens(letters, marks)
    }

    fn written_tokens(&self, letters: &str, marks: &[String]) -> Vec<TokenId> {
        self.dict.written_tokens(letters, marks)
    }

    fn pattern_tokens(&self, patterns: &[WordPattern]) -> Vec<TokenId> {
        self.dict.pattern_tokens(patterns)
    }

    fn key_tokens(&self, key: u32) -> std::borrow::Cow<'_, [TokenId]> {
        self.dict.key_tokens(key)
    }

    fn rows_of(&self, terms: &[Term]) -> Result<Vec<Row>, ReadError> {
        let searcher = self.reader.searcher();
        let mut out: Vec<u32> = Vec::new();
        for field in [self.f.tok, self.f.root, self.f.stem] {
            let ts: Vec<TTerm> = terms
                .iter()
                .map(|t| self.term(*t))
                .filter(|(f, _)| *f == field)
                .map(|(_, t)| t)
                .collect();
            if ts.is_empty() {
                continue;
            }
            let rows = searcher
                .search(&TermSetQuery::new(ts), &DocIds)
                .map_err(read_error)?;
            out = union_sorted(out, rows);
        }
        Ok(out)
    }

    fn analyses(&self, word: &str) -> Vec<Analysis> {
        self.dict.analyses(word)
    }

    /// The starts `(row, p)` of word 0, kept when word `i` is at `p + i`, word after word; the candidates of each
    /// next word are the rows still in.
    fn phrase_rows(&self, candidates: &[Row], words: &[&[TokenId]]) -> Result<Vec<Row>, ReadError> {
        let searcher = self.reader.searcher();
        let segment = searcher
            .segment_readers()
            .first()
            .ok_or_else(|| ReadError("the index has no segment".into()))?;
        let inv = segment.inverted_index(self.f.seq).map_err(read_error)?;
        let mut rows = candidates.to_vec();
        let mut starts: Option<Vec<u64>> = None;
        for (i, tokens) in words.iter().enumerate() {
            let i = u32::try_from(i).map_err(read_error)?;
            let here = phrase_starts(&inv, self.f.seq, &rows, tokens, i)?;
            let kept = match starts {
                None => here,
                Some(before) => {
                    let mut kept = Vec::with_capacity(before.len().min(here.len()));
                    let (mut a, mut b) = (0, 0);
                    while a < before.len() && b < here.len() {
                        match before[a].cmp(&here[b]) {
                            std::cmp::Ordering::Less => a += 1,
                            std::cmp::Ordering::Greater => b += 1,
                            std::cmp::Ordering::Equal => {
                                kept.push(before[a]);
                                a += 1;
                                b += 1;
                            }
                        }
                    }
                    kept
                }
            };
            rows = kept.iter().map(|&k| (k >> 32) as Row).collect();
            rows.dedup();
            starts = Some(kept);
            if rows.is_empty() {
                break;
            }
        }
        Ok(rows)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::search::query::{Combine, Mode, Search, search};
    use crate::search::testdata::toy;

    fn built() -> (tempfile::TempDir, TantivyIndex, MemIndex) {
        let mem = toy();
        let dir = tempfile::tempdir().expect("tempdir");
        build(dir.path(), &mem, 5).expect("build");
        let ix = TantivyIndex::open(dir.path()).expect("open");
        (dir, ix, mem)
    }

    #[test]
    fn rows_of_every_term_equal_the_memory_index() {
        let (_d, ix, mem) = built();
        let mut terms: Vec<Term> = (0..5).map(Term::Token).collect();
        terms.extend([
            Term::Root(10),
            Term::Stem(10, 3),
            Term::Stem(10, 4),
            Term::Root(99),
            Term::Token(77),
        ]);
        for t in &terms {
            assert_eq!(ix.rows_of(&[*t]), mem.rows_of(&[*t]), "{t:?}");
        }
        assert_eq!(ix.rows_of(&terms), mem.rows_of(&terms));
        assert_eq!(ix.rows_of(&[]), Ok(Vec::new()));
    }

    #[test]
    fn every_search_equals_the_memory_index() {
        let (_d, ix, mem) = built();
        for mode in [Mode::Exact, Mode::SemiExact, Mode::Stem, Mode::Root] {
            for text in [
                "كتاب",
                "كَتب",
                "كاتب",
                "كتب",
                "البيت",
                "كت*",
                "ك?تب",
                "*ت*",
                "?تاب",
                "كت* في",
                "في كت*",
                "*ب في",
                "كاتب كتاب",
                "في كتاب",
                "في كتب",
                "كتاب في",
            ] {
                for combine in [Combine::Any, Combine::All, Combine::Phrase] {
                    let spec = Search {
                        mode,
                        text,
                        combine,
                        misspell: false,
                    };
                    assert_eq!(
                        search(&ix, &spec),
                        search(&mem, &spec),
                        "{mode:?} {text} {combine:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_dictionary_survives_the_round_trip() {
        let (_d, ix, mem) = built();
        assert_eq!(ix.token_count(), mem.tokens.len());
        assert_eq!(ix.analyses("كاتب"), mem.analyses("كاتب"));
        assert_eq!(ix.key_tokens(10), mem.key_tokens(10));
    }

    #[test]
    fn a_prepared_index_gives_the_same_dictionary_and_searches() {
        let (d, shipped, mem) = built();
        assert!(!d.path().join(DICT_RAW).exists());
        assert!(!TantivyIndex::is_prepared(d.path()));
        TantivyIndex::prepare(d.path()).expect("prepare");
        assert!(d.path().join(DICT_RAW).is_file());
        assert!(TantivyIndex::is_prepared(d.path()));
        assert!(!d.path().join(format!("{DICT_RAW}.tmp")).exists());
        if cfg!(unix) {
            let mode = fs::metadata(d.path().join(DICT_RAW)).unwrap().permissions();
            assert!(
                mode.readonly(),
                "dict.bin is sealed read-only: it is mapped"
            );
        }
        let prepared = TantivyIndex::open(d.path()).expect("open prepared");
        assert!(prepared.dict.is_mapped());
        // preparing again replaces the sealed file
        TantivyIndex::prepare(d.path()).expect("prepare again");
        assert_eq!(prepared.dict, shipped.dict);
        for mode in [Mode::Exact, Mode::SemiExact, Mode::Stem, Mode::Root] {
            for text in ["كتاب", "كاتب", "كت*", "في كتب"] {
                let spec = Search {
                    mode,
                    text,
                    combine: Combine::Any,
                    misspell: true,
                };
                assert_eq!(
                    search(&prepared, &spec),
                    search(&mem, &spec),
                    "{mode:?} {text}"
                );
            }
        }
    }

    #[test]
    fn a_damaged_prepared_dictionary_gives_way_to_the_shipped_one() {
        let (d, shipped, _) = built();
        TantivyIndex::prepare(d.path()).expect("prepare");
        let raw = d.path().join(DICT_RAW);
        let bytes = fs::read(&raw).unwrap();
        // (the prepared file is read-only: it is replaced, not written in place)
        fs::remove_file(&raw).unwrap();
        fs::write(&raw, &bytes[..bytes.len() / 2]).unwrap();
        let opened = TantivyIndex::open(d.path()).expect("open with a damaged dict.bin");
        assert_eq!(opened.dict, shipped.dict);
        // without dict.bin.zst there is nothing to fall back on
        fs::remove_file(d.path().join(DICT)).unwrap();
        assert!(matches!(
            TantivyIndex::open(d.path()),
            Err(IndexError::Io(_))
        ));
    }

    #[test]
    fn a_dict_bin_of_another_index_is_not_read() {
        let (d, shipped, _) = built();
        // another index whose dictionary has one more token
        let mut other = toy();
        other.add_token(5, "قال", vec![]);
        other.finish();
        let od = tempfile::tempdir().expect("tempdir");
        build(od.path(), &other, 5).expect("build");
        TantivyIndex::prepare(od.path()).expect("prepare");
        assert_eq!(TantivyIndex::open(od.path()).unwrap().token_count(), 6);
        fs::copy(od.path().join(DICT_RAW), d.path().join(DICT_RAW)).unwrap();
        assert!(!TantivyIndex::is_prepared(d.path()));
        let opened = TantivyIndex::open(d.path()).expect("open");
        assert_eq!(opened.token_count(), 5);
        assert_eq!(opened.dict, shipped.dict);
    }

    #[test]
    fn opening_a_missing_index_is_an_error() {
        let dir = tempfile::tempdir().expect("tempdir");
        assert!(TantivyIndex::open(&dir.path().join("nothing")).is_err());
    }
}
