//! The word dictionary of the index in flat arrays (a hash map of strings per token and per word took
//! 800 MB). Tokens, the token sets of the keys and the analyses of words sit in a few arrays of integers and bytes,
//! looked up by binary search.
//!
//! Two forms on disk: `dict.bin.zst` (shipped: [`DictArrays`] in bincode with varints, compressed) and `dict.bin`
//! (made once at the first start by [`DictArrays::write_raw`]: what it was made from, then each array as its length
//! and its little-endian values). A [`CompactDict`] searches the bytes of `dict.bin` as they are: mapped from the file
//! ([`CompactDict::open`]), so the app holds only the pages a search reads, and the system can drop them again. Every
//! array is checked once when the file is opened ([`CompactDict::validate`]), and every lookup is bounds-checked: a
//! damaged file is an error, never a panic in a later search.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, Read, Write};
use std::ops::Range;

use serde::{Deserialize, Serialize};
use talib_mapped::FileBytes;

use crate::search::index::{Analysis, MemIndex, TokenId, WordPattern};
use crate::search::lexical::same_mark;

/// An analysis in 12 bytes (feature values and pattern ids fit; checked when built).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
struct Packed {
    root: u32,
    mp: u16,
    feats: [u8; 6],
}

impl Packed {
    fn of(a: &Analysis) -> Self {
        Self {
            root: a.root,
            mp: u16::try_from(a.mp).expect("pattern id fits 16 bits"),
            feats: a
                .feats
                .map(|f| u8::try_from(f).expect("feature value fits 8 bits")),
        }
    }

    fn from_le(c: &[u8; 12]) -> Self {
        Self {
            root: u32::from_le_bytes([c[0], c[1], c[2], c[3]]),
            mp: u16::from_le_bytes([c[4], c[5]]),
            feats: [c[6], c[7], c[8], c[9], c[10], c[11]],
        }
    }

    fn unpack(self) -> Analysis {
        Analysis {
            root: self.root,
            mp: u32::from(self.mp),
            feats: self.feats.map(u32::from),
        }
    }
}

/// The dictionary as built and shipped, each array in its own `Vec`: tokens (letters, harakat), the token sets of the
/// keys, the analyses of the words. Searched as a [`CompactDict`].
#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DictArrays {
    /// Letters of token `i`: `letters[letters_off[i]..letters_off[i + 1]]` (UTF-8).
    letters: Vec<u8>,
    letters_off: Vec<u32>,
    /// Harakat of token `i`, separated by a space.
    marks: Vec<u8>,
    marks_off: Vec<u32>,
    /// Token ids ordered by (letters, id).
    by_letters: Vec<u32>,
    /// Keys in ascending order, and the ascending tokens of key `i`: `key_tokens[key_off[i]..key_off[i + 1]]`.
    key_ids: Vec<u32>,
    key_off: Vec<u32>,
    key_tokens: Vec<u32>,
    /// Words with an analysis, in byte order, and the indices into `table` of word `i`.
    words: Vec<u8>,
    word_off: Vec<u32>,
    an_off: Vec<u32>,
    an_ids: Vec<u32>,
    /// The distinct analyses.
    table: Vec<Packed>,
}

/// The patterns of one set of harakat: one expression, or a set tested in one pass.
enum Matcher<'a> {
    One(&'a regex::bytes::Regex),
    Set(regex::bytes::RegexSet),
    /// The set could not be built (it compiled one by one): each in turn.
    Each(Vec<&'a regex::bytes::Regex>),
}

impl<'a> Matcher<'a> {
    fn grouped(patterns: &'a [WordPattern]) -> Vec<(&'a [String], Self)> {
        let mut groups: Vec<(&[String], Vec<&regex::bytes::Regex>)> = Vec::new();
        for p in patterns {
            match groups.iter_mut().find(|(m, _)| *m == p.marks.as_slice()) {
                Some((_, rs)) => rs.push(&p.regex),
                None => groups.push((&p.marks, vec![&p.regex])),
            }
        }
        groups
            .into_iter()
            .map(|(marks, rs)| {
                let m = match rs.as_slice() {
                    [one] => Self::One(one),
                    _ => regex::bytes::RegexSet::new(rs.iter().map(|r| r.as_str()))
                        .map_or_else(|_| Self::Each(rs), Self::Set),
                };
                (marks, m)
            })
            .collect()
    }

    fn is_match(&self, letters: &[u8]) -> bool {
        match self {
            Self::One(r) => r.is_match(letters),
            Self::Set(s) => s.is_match(letters),
            Self::Each(rs) => rs.iter().any(|r| r.is_match(letters)),
        }
    }
}

fn off(len: usize) -> u32 {
    u32::try_from(len).expect("dictionary section under 4 GB")
}

impl DictArrays {
    /// The flat form of an in-memory index.
    #[must_use]
    pub fn from_mem(src: &MemIndex) -> Self {
        let mut d = Self::default();
        d.letters_off.push(0);
        d.marks_off.push(0);
        for t in &src.tokens {
            d.letters.extend_from_slice(t.letters.as_bytes());
            d.letters_off.push(off(d.letters.len()));
            d.marks.extend_from_slice(t.marks.join(" ").as_bytes());
            d.marks_off.push(off(d.marks.len()));
        }
        let mut order: Vec<u32> = (0..off(src.tokens.len())).collect();
        order.retain(|&i| !src.tokens[i as usize].letters.is_empty());
        order.sort_by(|&a, &b| {
            src.tokens[a as usize]
                .letters
                .cmp(&src.tokens[b as usize].letters)
                .then(a.cmp(&b))
        });
        d.by_letters = order;
        let keys: BTreeMap<u32, &Vec<TokenId>> = src.keys.iter().map(|(k, v)| (*k, v)).collect();
        d.key_off.push(0);
        for (k, toks) in keys {
            d.key_ids.push(k);
            d.key_tokens.extend_from_slice(toks);
            d.key_off.push(off(d.key_tokens.len()));
        }
        let words: BTreeMap<&String, &Vec<Analysis>> = src.analyses.iter().collect();
        let mut index: BTreeMap<Packed, u32> = BTreeMap::new();
        d.word_off.push(0);
        d.an_off.push(0);
        for (w, list) in words {
            d.words.extend_from_slice(w.as_bytes());
            d.word_off.push(off(d.words.len()));
            for a in list {
                let p = Packed::of(a);
                let next = off(index.len());
                d.an_ids.push(*index.entry(p).or_insert(next));
            }
            d.an_off.push(off(d.an_ids.len()));
        }
        let mut table = vec![
            Packed {
                root: 0,
                mp: 0,
                feats: [0; 6]
            };
            index.len()
        ];
        for (p, i) in index {
            table[i as usize] = p;
        }
        d.table = table;
        d
    }
}

/// An array of little-endian u32 as it lies in the file's bytes (at any alignment: each is decoded when read).
#[derive(Clone, Copy)]
struct U32s<'a>(&'a [[u8; 4]]);

impl<'a> U32s<'a> {
    fn of(bytes: &'a [u8]) -> Self {
        Self(bytes.as_chunks::<4>().0)
    }

    fn len(self) -> usize {
        self.0.len()
    }

    /// Item `i` (panics past the end, as indexing a slice does).
    fn at(self, i: usize) -> u32 {
        u32::from_le_bytes(self.0[i])
    }

    /// Items `i` and `i + 1`, as a range of `usize`.
    fn span(self, i: usize) -> Range<usize> {
        self.at(i) as usize..self.at(i + 1) as usize
    }

    fn iter(self) -> impl Iterator<Item = u32> + 'a {
        self.0.iter().map(|c| u32::from_le_bytes(*c))
    }

    fn pairs(self) -> impl Iterator<Item = (u32, u32)> + 'a {
        self.0
            .windows(2)
            .map(|w| (u32::from_le_bytes(w[0]), u32::from_le_bytes(w[1])))
    }
}

/// Where each array lies in the bytes of a `dict.bin` (byte ranges).
#[derive(Debug, Clone, PartialEq, Eq)]
struct Layout {
    letters: Range<usize>,
    letters_off: Range<usize>,
    marks: Range<usize>,
    marks_off: Range<usize>,
    by_letters: Range<usize>,
    key_ids: Range<usize>,
    key_off: Range<usize>,
    key_tokens: Range<usize>,
    words: Range<usize>,
    word_off: Range<usize>,
    an_off: Range<usize>,
    an_ids: Range<usize>,
    table: Range<usize>,
}

/// Reads the lengths of a `dict.bin` in order, each checked against the bytes left.
struct Cursor<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Cursor<'_> {
    /// The next array of items of `size` bytes: its length (u64), then its bytes.
    fn array(&mut self, size: usize) -> io::Result<Range<usize>> {
        let len = self
            .bytes
            .get(self.at..self.at + 8)
            .ok_or_else(|| damaged("truncated"))?;
        self.at += 8;
        let n = u64::from_le_bytes(len.try_into().map_err(|_| damaged("truncated"))?);
        let left = (self.bytes.len() - self.at) as u64;
        let bytes = n
            .checked_mul(size as u64)
            .filter(|&b| b <= left)
            .ok_or_else(|| damaged("length"))?;
        let start = self.at;
        self.at += usize::try_from(bytes).map_err(|_| damaged("length"))?;
        Ok(start..self.at)
    }
}

impl Layout {
    /// The layout of a whole `dict.bin` made from `source` (only the header and the lengths are read).
    fn read(bytes: &[u8], source: &[u8]) -> io::Result<Self> {
        if bytes.get(..RAW_MAGIC.len()) != Some(RAW_MAGIC.as_slice()) {
            return Err(damaged("not a dictionary of this layout"));
        }
        let mut c = Cursor {
            bytes,
            at: RAW_MAGIC.len(),
        };
        if bytes[c.array(1)?] != *source {
            return Err(damaged(
                "made from another dictionary or index (stale): run prepare again",
            ));
        }
        let layout = Self {
            letters: c.array(1)?,
            letters_off: c.array(4)?,
            marks: c.array(1)?,
            marks_off: c.array(4)?,
            by_letters: c.array(4)?,
            key_ids: c.array(4)?,
            key_off: c.array(4)?,
            key_tokens: c.array(4)?,
            words: c.array(1)?,
            word_off: c.array(4)?,
            an_off: c.array(4)?,
            an_ids: c.array(4)?,
            table: c.array(12)?,
        };
        if c.at != bytes.len() {
            return Err(damaged("bytes after the end"));
        }
        Ok(layout)
    }
}

/// The dictionary searched: the bytes of a `dict.bin` (mapped, or in memory) and where each array lies in them.
#[derive(Debug)]
pub struct CompactDict {
    bytes: FileBytes,
    at: Layout,
}

/// Two dictionaries are equal when their arrays are (what they were made from aside).
impl PartialEq for CompactDict {
    fn eq(&self, other: &Self) -> bool {
        let arrays = |d: &Self| {
            let a = &d.at;
            [
                &a.letters,
                &a.letters_off,
                &a.marks,
                &a.marks_off,
                &a.by_letters,
                &a.key_ids,
                &a.key_off,
                &a.key_tokens,
                &a.words,
                &a.word_off,
                &a.an_off,
                &a.an_ids,
                &a.table,
            ]
            .map(|r| d.bytes[r.clone()].to_vec())
        };
        arrays(self) == arrays(other)
    }
}

impl CompactDict {
    /// The dictionary in `bytes`, a whole `dict.bin` made from `source`, checked ([`CompactDict::validate`]).
    ///
    /// # Errors
    /// `InvalidData` when the bytes are not a whole, sound `dict.bin` of this layout made from `source`.
    pub fn from_bytes(bytes: FileBytes, source: &[u8]) -> io::Result<Self> {
        let at = Layout::read(&bytes, source)?;
        let d = Self { bytes, at };
        d.validate()?;
        Ok(d)
    }

    /// The dictionary of `arrays`, laid out in memory as a `dict.bin` (when there is no `dict.bin` to map).
    ///
    /// # Errors
    /// `InvalidData` when the arrays are not sound.
    pub fn from_arrays(arrays: &DictArrays) -> io::Result<Self> {
        let mut bytes = Vec::new();
        arrays.write_raw(&mut bytes, b"")?;
        Self::from_bytes(bytes.into(), b"")
    }

    /// Opens a `dict.bin` made from `source`. It is checked through one mapping of the file, which is then dropped,
    /// and searched through a second one: the check reads every page, and the app keeps none of them; a search reads
    /// only the pages it needs. The second mapping is of the same open file, which nothing changes once written (see
    /// `talib_mapped`): its lengths are read again (a few bytes) and must be the ones checked.
    ///
    /// # Errors
    /// When the file cannot be read, or (`InvalidData`) it is not a whole, sound `dict.bin` of this layout made from
    /// `source`.
    pub fn open(file: &File, source: &[u8]) -> io::Result<Self> {
        let checked = Self::from_bytes(FileBytes::map(file)?, source)?;
        if !checked.bytes.is_mapped() {
            return Ok(checked);
        }
        let at = checked.at.clone();
        drop(checked);
        let bytes = FileBytes::map(file)?;
        if Layout::read(&bytes, source)? != at {
            return Err(damaged("changed while it was opened"));
        }
        Ok(Self { bytes, at })
    }

    /// Whether the dictionary is a mapping of its file (not a copy in memory).
    #[must_use]
    pub fn is_mapped(&self) -> bool {
        self.bytes.is_mapped()
    }

    fn b(&self, r: &Range<usize>) -> &[u8] {
        &self.bytes[r.clone()]
    }

    fn n(&self, r: &Range<usize>) -> U32s<'_> {
        U32s::of(self.b(r))
    }

    fn packed(&self, i: usize) -> Packed {
        Packed::from_le(&self.b(&self.at.table).as_chunks::<12>().0[i])
    }

    /// Number of tokens.
    #[must_use]
    pub fn token_count(&self) -> usize {
        self.n(&self.at.letters_off).len().saturating_sub(1)
    }

    /// The letters of token `i` as stored (UTF-8 bytes; compared and matched as bytes, never decoded).
    fn letters_of(&self, i: usize) -> &[u8] {
        &self.b(&self.at.letters)[self.n(&self.at.letters_off).span(i)]
    }

    fn marks_of(&self, i: usize) -> &str {
        std::str::from_utf8(&self.b(&self.at.marks)[self.n(&self.at.marks_off).span(i)])
            .unwrap_or("")
    }

    fn has_all(&self, i: usize, wanted: &[String]) -> bool {
        if wanted.is_empty() {
            return true;
        }
        let have = self.marks_of(i);
        wanted
            .iter()
            .all(|w| have.split(' ').any(|m| same_mark(m, w)))
    }

    /// The tokens in letter order from the first whose letters are not below `letters`.
    fn by_letters_from(&self, letters: &[u8]) -> impl Iterator<Item = u32> + '_ {
        let by = self.n(&self.at.by_letters).0;
        let start =
            by.partition_point(|c| self.letters_of(u32::from_le_bytes(*c) as usize) < letters);
        U32s(&by[start..]).iter()
    }

    /// Tokens whose letters are `letters` and whose harakat contain all `marks`.
    #[must_use]
    pub fn exact_tokens(&self, letters: &str, marks: &[String]) -> Vec<TokenId> {
        let l = letters.as_bytes();
        self.by_letters_from(l)
            .take_while(|&t| self.letters_of(t as usize) == l)
            .filter(|&t| self.has_all(t as usize, marks))
            .collect()
    }

    /// Tokens whose letters are `letters` and whose harakat are `marks`, all of them and no others.
    #[must_use]
    pub fn written_tokens(&self, letters: &str, marks: &[String]) -> Vec<TokenId> {
        let mut found = self.exact_tokens(letters, marks);
        found.retain(|&t| self.marks_of(t as usize).split_whitespace().count() == marks.len());
        found
    }

    /// Tokens (ascending) that match one of the patterns with its harakat. When every pattern starts with letters,
    /// only the tokens with those first letters are read (a range of `by_letters`); otherwise one pass over the
    /// dictionary tests all the patterns at once (a `RegexSet` per set of harakat).
    #[must_use]
    pub fn pattern_tokens(&self, patterns: &[WordPattern]) -> Vec<TokenId> {
        let mut out = Vec::new();
        if patterns.iter().all(|p| !p.prefix.is_empty()) {
            for p in patterns {
                let prefix = p.prefix.as_bytes();
                for t in self.by_letters_from(prefix) {
                    let l = self.letters_of(t as usize);
                    if !l.starts_with(prefix) {
                        break;
                    }
                    if p.regex.is_match(l) && self.has_all(t as usize, &p.marks) {
                        out.push(t);
                    }
                }
            }
            out.sort_unstable();
            out.dedup();
            return out;
        }
        let matchers = Matcher::grouped(patterns);
        for i in 0..self.token_count() {
            let l = self.letters_of(i);
            if !l.is_empty()
                && matchers
                    .iter()
                    .any(|(marks, m)| m.is_match(l) && self.has_all(i, marks))
            {
                out.push(off(i));
            }
        }
        out
    }

    /// The tokens of a morphological key (empty when the key has no record).
    #[must_use]
    pub fn key_tokens(&self, key: u32) -> Cow<'_, [TokenId]> {
        let ids = self.n(&self.at.key_ids);
        match ids.0.binary_search_by(|c| u32::from_le_bytes(*c).cmp(&key)) {
            Ok(i) => {
                let span = self.n(&self.at.key_off).span(i);
                U32s(&self.n(&self.at.key_tokens).0[span]).iter().collect()
            }
            Err(_) => Cow::Borrowed(&[]),
        }
    }

    /// The analyses of a word (empty when the word was never analysed).
    #[must_use]
    pub fn analyses(&self, word: &str) -> Vec<Analysis> {
        let (words, word_off) = (self.b(&self.at.words), self.n(&self.at.word_off));
        let n = word_off.len().saturating_sub(1);
        let word_at = |i: usize| &words[word_off.span(i)];
        let (mut lo, mut hi) = (0usize, n);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if word_at(mid) < word.as_bytes() {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        if lo >= n || word_at(lo) != word.as_bytes() {
            return Vec::new();
        }
        let span = self.n(&self.at.an_off).span(lo);
        U32s(&self.n(&self.at.an_ids).0[span])
            .iter()
            .map(|i| self.packed(i as usize).unpack())
            .collect()
    }
}

/// The first bytes of `dict.bin`: name and version of the layout (2: the source follows the magic).
const RAW_MAGIC: &[u8; 8] = b"TDICT\x00\x00\x02";

fn write_len(w: &mut impl Write, n: usize) -> io::Result<()> {
    w.write_all(&(n as u64).to_le_bytes())
}

fn write_bytes(w: &mut impl Write, v: &[u8]) -> io::Result<()> {
    write_len(w, v.len())?;
    w.write_all(v)
}

fn write_u32s(w: &mut impl Write, v: &[u32]) -> io::Result<()> {
    write_len(w, v.len())?;
    for chunk in v.chunks(1 << 16) {
        let bytes: Vec<u8> = chunk.iter().flat_map(|x| x.to_le_bytes()).collect();
        w.write_all(&bytes)?;
    }
    Ok(())
}

fn damaged(what: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, format!("dict.bin: {what}"))
}

/// Offsets that cut `len` bytes or items into `count` pieces: `count + 1` of them, rising, the last one `len`.
fn check_offsets(offsets: U32s<'_>, count: usize, len: usize, what: &str) -> io::Result<()> {
    let rising = offsets.pairs().all(|(a, b)| a <= b);
    let last = offsets.len().checked_sub(1).map(|i| offsets.at(i) as usize);
    if offsets.len() != count + 1 || !rising || last != Some(len) {
        return Err(damaged(&format!("{what} offsets")));
    }
    Ok(())
}

impl DictArrays {
    /// Writes the dictionary as `dict.bin`: [`RAW_MAGIC`], `source` (what it was made from, as its length and
    /// bytes), then every array as its length (u64) and its values, little-endian.
    ///
    /// # Errors
    /// When writing fails.
    pub fn write_raw(&self, w: &mut impl Write, source: &[u8]) -> io::Result<()> {
        w.write_all(RAW_MAGIC)?;
        write_bytes(w, source)?;
        write_bytes(w, &self.letters)?;
        write_u32s(w, &self.letters_off)?;
        write_bytes(w, &self.marks)?;
        write_u32s(w, &self.marks_off)?;
        write_u32s(w, &self.by_letters)?;
        write_u32s(w, &self.key_ids)?;
        write_u32s(w, &self.key_off)?;
        write_u32s(w, &self.key_tokens)?;
        write_bytes(w, &self.words)?;
        write_u32s(w, &self.word_off)?;
        write_u32s(w, &self.an_off)?;
        write_u32s(w, &self.an_ids)?;
        write_len(w, self.table.len())?;
        for chunk in self.table.chunks(1 << 16) {
            let mut bytes = Vec::with_capacity(chunk.len() * 12);
            for p in chunk {
                bytes.extend_from_slice(&p.root.to_le_bytes());
                bytes.extend_from_slice(&p.mp.to_le_bytes());
                bytes.extend_from_slice(&p.feats);
            }
            w.write_all(&bytes)?;
        }
        Ok(())
    }
}

impl CompactDict {
    /// What a `dict.bin` says it was made from: only its header is read.
    ///
    /// # Errors
    /// When reading fails or (`InvalidData`) the file is not a `dict.bin` of this layout.
    pub fn raw_source(r: &mut impl Read, len: u64) -> io::Result<Vec<u8>> {
        let mut magic = [0u8; 8];
        r.read_exact(&mut magic)?;
        if &magic != RAW_MAGIC {
            return Err(damaged("not a dictionary of this layout"));
        }
        let mut n = [0u8; 8];
        r.read_exact(&mut n)?;
        let n = u64::from_le_bytes(n);
        if n > len {
            return Err(damaged("length"));
        }
        let mut source = Vec::new();
        r.take(n).read_to_end(&mut source)?;
        if source.len() as u64 != n {
            return Err(damaged("truncated"));
        }
        Ok(source)
    }

    /// Checks what every lookup relies on: offsets rise and end at their array's length, every token id is below the
    /// token count, every analysis index within the table, keys ascend, and the tokens are in letter order.
    ///
    /// # Errors
    /// `InvalidData` naming the first array that is not sound.
    pub fn validate(&self) -> io::Result<()> {
        let a = &self.at;
        let letters_off = self.n(&a.letters_off);
        let n = letters_off.len().saturating_sub(1);
        check_offsets(letters_off, n, a.letters.len(), "letters")?;
        check_offsets(self.n(&a.marks_off), n, a.marks.len(), "harakat")?;
        let below = |ids: U32s<'_>, max: usize| ids.iter().all(|t| (t as usize) < max);
        let by_letters = self.n(&a.by_letters);
        if !below(by_letters, n)
            || !by_letters
                .pairs()
                .all(|(x, y)| self.letters_of(x as usize) <= self.letters_of(y as usize))
        {
            return Err(damaged("token order"));
        }
        let key_ids = self.n(&a.key_ids);
        if !key_ids.pairs().all(|(x, y)| x < y) {
            return Err(damaged("key order"));
        }
        let key_tokens = self.n(&a.key_tokens);
        check_offsets(self.n(&a.key_off), key_ids.len(), key_tokens.len(), "key")?;
        if !below(key_tokens, n) {
            return Err(damaged("key tokens"));
        }
        let word_off = self.n(&a.word_off);
        let words = word_off.len().saturating_sub(1);
        check_offsets(word_off, words, a.words.len(), "word")?;
        let an_ids = self.n(&a.an_ids);
        check_offsets(self.n(&a.an_off), words, an_ids.len(), "analysis")?;
        if !below(an_ids, a.table.len() / 12) {
            return Err(damaged("analyses"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::search::testdata::toy;

    const SOURCE: &[u8] = b"123:segment";

    fn raw(d: &DictArrays) -> Vec<u8> {
        let mut out = Vec::new();
        d.write_raw(&mut out, SOURCE).unwrap();
        out
    }

    fn read(bytes: &[u8]) -> io::Result<CompactDict> {
        CompactDict::from_bytes(bytes.to_vec().into(), SOURCE)
    }

    #[test]
    fn the_raw_form_reads_back_equal() {
        let d = DictArrays::from_mem(&toy());
        assert!(!d.table.is_empty() && !d.letters.is_empty());
        let back = read(&raw(&d)).unwrap();
        assert_eq!(back, CompactDict::from_arrays(&d).unwrap());
        assert_eq!(back.token_count(), toy().tokens.len());
        assert!(back.validate().is_ok() && !back.is_mapped());
        // another index's dictionary is another dictionary: one token more
        let mut other = toy();
        other.add_token(5, "قال", vec![]);
        other.finish();
        let other = CompactDict::from_arrays(&DictArrays::from_mem(&other)).unwrap();
        assert_ne!(back, other);
    }

    // the harakat asked must all be among the token's: كتب has a fatha on its third letter, nothing else
    #[test]
    fn a_token_is_found_with_harakat_it_has_and_not_with_others() {
        let d = CompactDict::from_arrays(&DictArrays::from_mem(&toy())).unwrap();
        assert_eq!(d.exact_tokens("كتب", &[]), [0]);
        assert_eq!(d.exact_tokens("كتب", &["3:\u{064E}".to_owned()]), [0]);
        assert!(d.exact_tokens("كتب", &["1:\u{064F}".to_owned()]).is_empty());
    }

    /// Patterns that start with a wildcard are tested in one pass, grouped by their harakat: each pattern keeps its own
    /// harakat, also beside a pattern with others (كتب has a fatha on its third letter, كاتب no harakat at all).
    #[test]
    fn patterns_with_different_harakat_each_keep_their_own() {
        use crate::search::index::{MorphIndex, WordPattern};
        use crate::search::lexical::wildcard_regex;
        let pattern = |letters: &str, marks: &[&str]| WordPattern {
            regex: regex::bytes::Regex::new(&wildcard_regex(letters).unwrap()).unwrap(),
            // a leading wildcard: no first letters to narrow the dictionary, so the one pass is taken
            prefix: String::new(),
            marks: marks.iter().map(|&m| m.to_owned()).collect(),
        };
        let fatha_on_3 = "3:\u{064E}";
        let damma_on_1 = "1:\u{064F}";
        let mem = toy();
        let d = CompactDict::from_arrays(&DictArrays::from_mem(&mem)).unwrap();
        for (patterns, want) in [
            // كتب with its fatha, كاتب with no harakat asked: both
            (
                vec![pattern("?تب", &[fatha_on_3]), pattern("?اتب", &[])],
                vec![0, 1],
            ),
            // the same two the other way round
            (
                vec![pattern("?اتب", &[]), pattern("?تب", &[fatha_on_3])],
                vec![0, 1],
            ),
            // كاتب with a damma it lacks: not found, though the pattern beside it asks for none
            (
                vec![pattern("?تب", &[]), pattern("?اتب", &[damma_on_1])],
                vec![0],
            ),
            // كتب with a damma it lacks: not found, though the pattern beside it asks for its fatha
            (
                vec![
                    pattern("?اتب", &[fatha_on_3]),
                    pattern("?تب", &[damma_on_1]),
                ],
                vec![],
            ),
        ] {
            assert_eq!(d.pattern_tokens(&patterns), want);
            assert_eq!(MorphIndex::pattern_tokens(&mem, &patterns), want);
        }
    }

    /// Every lookup gives what the in-memory index gives, the dictionary in memory or mapped from its file.
    #[test]
    fn lookups_agree_with_the_index_in_memory_and_mapped() {
        use crate::search::index::MorphIndex;
        let mem = toy();
        let arrays = DictArrays::from_mem(&mem);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("dict.bin");
        std::fs::write(&path, raw(&arrays)).unwrap();
        let mapped = CompactDict::open(&File::open(&path).unwrap(), SOURCE).unwrap();
        assert!(mapped.is_mapped());
        for d in [CompactDict::from_arrays(&arrays).unwrap(), mapped] {
            assert_eq!(d.token_count(), mem.tokens.len());
            for (letters, marks) in [("كتب", vec![]), ("كاتب", vec![]), ("لا يوجد", vec![])]
            {
                assert_eq!(
                    d.exact_tokens(letters, &marks),
                    mem.exact_tokens(letters, &marks)
                );
            }
            for key in mem.keys.keys().copied().chain([u32::MAX]) {
                assert_eq!(d.key_tokens(key), mem.key_tokens(key), "key {key}");
            }
            for word in mem.analyses.keys().map(String::as_str).chain(["لا يوجد"]) {
                assert_eq!(d.analyses(word), MorphIndex::analyses(&mem, word), "{word}");
            }
        }
    }

    #[test]
    fn opening_a_file_of_another_source_or_a_damaged_one_fails() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("dict.bin");
        let mut bytes = raw(&DictArrays::from_mem(&toy()));
        std::fs::write(&path, &bytes).unwrap();
        let err = CompactDict::open(&File::open(&path).unwrap(), b"other").unwrap_err();
        assert!(err.to_string().contains("stale"), "{err}");
        bytes.pop();
        std::fs::write(&path, &bytes).unwrap();
        let err = CompactDict::open(&File::open(&path).unwrap(), SOURCE).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn a_truncated_or_foreign_raw_file_is_an_error() {
        let bytes = raw(&DictArrays::from_mem(&toy()));
        for cut in [0, 4, 8, 20, bytes.len() - 1] {
            let err = read(&bytes[..cut]).unwrap_err();
            assert_eq!(
                err.kind(),
                io::ErrorKind::InvalidData,
                "cut at {cut}: {err}"
            );
        }
        let mut longer = bytes.clone();
        longer.push(0);
        assert!(read(&longer).is_err());
        let mut foreign = bytes;
        foreign[0] = b'X';
        assert!(read(&foreign).is_err());
    }

    #[test]
    fn a_file_made_from_another_source_is_stale() {
        let bytes = raw(&DictArrays::from_mem(&toy()));
        let err = CompactDict::from_bytes(bytes.into(), b"124:segment").unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
        assert!(err.to_string().contains("stale"), "{err}");
    }

    #[test]
    fn the_source_is_read_from_the_header_alone() {
        let bytes = raw(&DictArrays::from_mem(&toy()));
        let len = bytes.len() as u64;
        assert_eq!(
            CompactDict::raw_source(&mut &bytes[..], len).unwrap(),
            SOURCE
        );
        assert!(CompactDict::raw_source(&mut &bytes[..12], len).is_err());
        let mut huge = RAW_MAGIC.to_vec();
        huge.extend_from_slice(&u64::MAX.to_le_bytes());
        // refused for its length, before reading on
        let err = CompactDict::raw_source(&mut &huge[..], 16).unwrap_err();
        assert!(err.to_string().contains("length"), "{err}");
    }

    #[test]
    fn a_file_of_the_first_layout_is_refused() {
        let mut bytes = raw(&DictArrays::from_mem(&toy()));
        bytes[7] = 1;
        assert_eq!(read(&bytes).unwrap_err().kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn a_huge_length_fails_without_allocating() {
        let mut bytes = RAW_MAGIC.to_vec();
        bytes.extend_from_slice(&u64::MAX.to_le_bytes());
        assert!(read(&bytes).is_err());
        // a length within u64 but past the file
        let mut bytes = RAW_MAGIC.to_vec();
        bytes.extend_from_slice(&(1u64 << 40).to_le_bytes());
        assert_eq!(read(&bytes).unwrap_err().kind(), io::ErrorKind::InvalidData);
    }

    type Damage = Box<dyn Fn(&mut DictArrays)>;

    /// Every way a whole file can be unsound: each is `InvalidData` from `validate`, never a panic later.
    #[test]
    fn a_whole_but_unsound_dictionary_is_refused() {
        let good = DictArrays::from_mem(&toy());
        let damages: Vec<(&str, Damage)> = vec![
            (
                "letters offset past the end",
                Box::new(|d| *d.letters_off.last_mut().unwrap() += 1),
            ),
            (
                "falling letters offsets",
                Box::new(|d| d.letters_off.swap(1, 2)),
            ),
            (
                "harakat offsets of another count",
                Box::new(|d| {
                    d.marks_off.pop();
                }),
            ),
            ("a token past the count", Box::new(|d| d.by_letters[0] = 99)),
            (
                "tokens out of letter order",
                Box::new(|d| d.by_letters.swap(0, 1)),
            ),
            ("keys out of order", Box::new(|d| d.key_ids.swap(0, 1))),
            (
                "key offsets past the end",
                Box::new(|d| *d.key_off.last_mut().unwrap() += 1),
            ),
            (
                "a key token past the count",
                Box::new(|d| d.key_tokens[0] = 99),
            ),
            (
                "word offsets past the end",
                Box::new(|d| *d.word_off.last_mut().unwrap() += 1),
            ),
            (
                "analysis offsets of another count",
                Box::new(|d| d.an_off.push(0)),
            ),
            ("an analysis past the table", Box::new(|d| d.an_ids[0] = 99)),
            // one past the last valid value: the bounds are strict
            (
                "a key token at the count",
                Box::new(|d| d.key_tokens[0] = u32::try_from(d.letters_off.len() - 1).unwrap()),
            ),
            ("a key repeated", Box::new(|d| d.key_ids[1] = d.key_ids[0])),
            (
                "an analysis at the table's end",
                Box::new(|d| d.an_ids[0] = u32::try_from(d.table.len()).unwrap()),
            ),
        ];
        for (what, damage) in damages {
            let mut d = DictArrays::from_mem(&toy());
            damage(&mut d);
            assert_ne!(d, good, "{what}: the damage changed nothing");
            let err = read(&raw(&d)).unwrap_err();
            assert_eq!(err.kind(), io::ErrorKind::InvalidData, "{what}: {err}");
        }
    }
}
