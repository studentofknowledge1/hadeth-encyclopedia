//! The learned model (`model.bin`, zstd): pattern templates, roots, stems, affix entries, lexicon counts and the
//! integer trees. The model was trained once, outside this project, from the analyses of the corpus words; every
//! section is read as it was written.

use std::collections::HashMap;

use thiserror::Error;

/// Errors of reading a model.
#[derive(Debug, Error)]
pub enum ModelError {
    /// The file is not a model of this format.
    #[error("not a morph model: {0}")]
    Format(String),
    /// The model could not be decompressed.
    #[error("model: {0}")]
    Io(#[from] std::io::Error),
}

/// One affix entry: six feature values, the prefix and suffix letters, and the mutation that goes with them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// The six affix feature values.
    pub feats: [u32; 6],
    /// Letters before the stem.
    pub prefix: String,
    /// Letters after the stem.
    pub suffix: String,
    /// The stem's first letter and the letter written in its place (two chars), or empty.
    pub first: Vec<char>,
    /// A dropped final letter of the stem, or empty.
    pub dropped: Vec<char>,
    /// How many training analyses had this entry.
    pub support: u32,
}

/// A node of an integer tree.
#[derive(Debug, Clone, Copy)]
pub struct Node {
    /// Feature tested.
    pub feature: u32,
    /// Go left when the feature is at most this.
    pub threshold: i32,
    /// Left child.
    pub left: u32,
    /// Right child.
    pub right: u32,
    /// Leaf value in fixed point.
    pub value: i64,
    /// Whether this is a leaf.
    pub leaf: bool,
}

/// Everything the analyser knows.
#[derive(Debug, Default)]
pub struct Model {
    /// Pattern id -> its letters without harakat (ف ع ل are the root slots).
    pub patterns: HashMap<u32, Vec<char>>,
    /// Root id -> text.
    pub roots: HashMap<u32, String>,
    /// Root text -> id (the lexicon).
    pub root_ids: HashMap<String, u32>,
    /// The (root, pattern) pairs of the lexicon.
    pub stems: Vec<(u32, u32)>,
    /// Entries by prefix, then suffix.
    pub entries: HashMap<String, HashMap<String, Vec<Entry>>>,
    /// Longest prefix and suffix of an entry, in chars.
    pub max_prefix: usize,
    /// Longest suffix.
    pub max_suffix: usize,
    /// The lexicon's counts, by table and key (the key's parts joined by commas).
    pub counts: HashMap<&'static str, HashMap<String, u32>>,
    /// Base score of the trees.
    pub base: i64,
    /// A candidate is kept when its score is at least this.
    pub threshold: i64,
    /// A word with no candidate at the threshold keeps the candidates scoring at least this.
    pub fallback: i64,
    /// The trees.
    pub trees: Vec<Vec<Node>>,
    /// Stem string -> (root, pattern) pairs.
    pub stem_index: HashMap<String, Vec<(u32, u32)>>,
    /// Pattern ids by template length.
    pub by_len: HashMap<usize, Vec<u32>>,
}

struct Reader<'a> {
    b: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn take(&mut self, n: usize) -> Result<&[u8], ModelError> {
        if self.at + n > self.b.len() {
            return Err(ModelError::Format("truncated".into()));
        }
        let s = &self.b[self.at..self.at + n];
        self.at += n;
        Ok(s)
    }

    fn u32(&mut self) -> Result<u32, ModelError> {
        let s = self.take(4)?;
        Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    }

    fn i32(&mut self) -> Result<i32, ModelError> {
        let s = self.take(4)?;
        Ok(i32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    }

    fn i64(&mut self) -> Result<i64, ModelError> {
        let s = self.take(8)?;
        let mut a = [0u8; 8];
        a.copy_from_slice(s);
        Ok(i64::from_le_bytes(a))
    }

    fn string(&mut self) -> Result<String, ModelError> {
        let n = self.u32()? as usize;
        String::from_utf8(self.take(n)?.to_vec()).map_err(|e| ModelError::Format(e.to_string()))
    }
}

/// The letters of `s` without harakat (U+064B..U+0652 and U+0670).
#[must_use]
pub fn bare(s: &str) -> String {
    s.chars()
        .filter(|&c| !(('\u{064b}'..='\u{0652}').contains(&c) || c == '\u{0670}'))
        .collect()
}

impl Model {
    /// Reads a model from the bytes of `model.bin` (zstd).
    ///
    /// # Errors
    /// [`ModelError`] when the bytes are not a model.
    pub fn load(bytes: &[u8]) -> Result<Self, ModelError> {
        let raw = zstd::decode_all(bytes)?;
        let mut r = Reader { b: &raw, at: 0 };
        if r.take(8)? != b"TMOR0001" {
            return Err(ModelError::Format("wrong magic".into()));
        }
        let mut m = Self::default();
        for _ in 0..r.u32()? {
            let id = r.u32()?;
            m.patterns.insert(id, r.string()?.chars().collect());
        }
        for _ in 0..r.u32()? {
            let id = r.u32()?;
            let text = r.string()?;
            m.root_ids.insert(text.clone(), id);
            m.roots.insert(id, text);
        }
        for _ in 0..r.u32()? {
            let root = r.u32()?;
            let mp = r.u32()?;
            m.stems.push((root, mp));
        }
        for _ in 0..r.u32()? {
            let mut feats = [0u32; 6];
            for f in &mut feats {
                *f = r.u32()?;
            }
            let prefix = r.string()?;
            let suffix = r.string()?;
            let first: Vec<char> = r.string()?.chars().collect();
            let dropped: Vec<char> = r.string()?.chars().collect();
            let support = r.u32()?;
            m.max_prefix = m.max_prefix.max(prefix.chars().count());
            m.max_suffix = m.max_suffix.max(suffix.chars().count());
            m.entries
                .entry(prefix.clone())
                .or_default()
                .entry(suffix.clone())
                .or_default()
                .push(Entry {
                    feats,
                    prefix,
                    suffix,
                    first,
                    dropped,
                    support,
                });
        }
        for kind in ["stem", "root", "pat", "mf", "f", "rcf", "rcm", "mfj"] {
            let mut table = HashMap::new();
            for _ in 0..r.u32()? {
                let parts = r.u32()?;
                let mut key = String::new();
                for i in 0..parts {
                    if i > 0 {
                        key.push(',');
                    }
                    if r.u32()? == 0xFFFF_FFFF {
                        key.push_str(&r.string()?);
                    } else {
                        key.push_str(&r.u32()?.to_string());
                    }
                }
                table.insert(key, r.u32()?);
            }
            m.counts.insert(kind, table);
        }
        m.base = r.i64()?;
        for _ in 0..r.u32()? {
            let n = r.u32()?;
            let mut tree = Vec::with_capacity(n as usize);
            for _ in 0..n {
                tree.push(Node {
                    feature: r.u32()?,
                    threshold: r.i32()?,
                    left: r.u32()?,
                    right: r.u32()?,
                    value: r.i64()?,
                    leaf: r.u32()? == 1,
                });
            }
            m.trees.push(tree);
        }
        m.threshold = r.i64()?;
        m.fallback = r.i64()?;
        m.index();
        Ok(m)
    }

    pub(crate) fn index(&mut self) {
        for (&id, p) in &self.patterns {
            if p.iter().any(|c| "فعل".contains(*c)) {
                self.by_len.entry(p.len()).or_default().push(id);
            }
        }
        for v in self.by_len.values_mut() {
            v.sort_unstable();
        }
        for &(root, mp) in &self.stems {
            let s = self.stem_of(root, mp);
            if !s.is_empty() {
                self.stem_index.entry(s).or_default().push((root, mp));
            }
        }
    }

    /// The stem written without harakat: the pattern with the root's letters in its slots (or the root itself for
    /// a pattern 0, a whole word of the lexicon).
    #[must_use]
    pub fn stem_of(&self, root: u32, mp: u32) -> String {
        let Some(text) = self.roots.get(&root) else {
            return String::new();
        };
        if mp == 0 {
            return bare(text);
        }
        let Some(pattern) = self.patterns.get(&mp) else {
            return String::new();
        };
        let letters: Vec<char> = text.chars().collect();
        let n = letters.len();
        let mut out = String::new();
        let mut l = 0usize;
        for &ch in pattern {
            match ch {
                'ف' => out.push(letters[0]),
                'ع' => out.push(if n > 1 { letters[1] } else { '?' }),
                'ل' => {
                    let idx = 2 + l;
                    l += 1;
                    out.push(if n > idx { letters[idx] } else { '?' });
                }
                c => out.push(c),
            }
        }
        out
    }

    /// A count of the lexicon (0 when the key is absent).
    #[must_use]
    pub fn count(&self, kind: &str, key: &str) -> i64 {
        self.counts
            .get(kind)
            .and_then(|t| t.get(key))
            .map_or(0, |&c| i64::from(c))
    }
}
