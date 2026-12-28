//! The word analyser of words outside the corpus.
//!
//! A word is read as prefix + stem + suffix. The affix entries learned from the analyses of the corpus say which letters
//! carry which of the six affix features and how the stem is changed next to them (the verb-prefix letter, a dropped
//! final letter, hamza seats). The stem is a (root, pattern) pair of the lexicon or one made from a pattern template and
//! a root of the lexicon. Candidates are kept or dropped by integer trees over counts of the lexicon; no floating point
//! is used. The analyses the index holds of the corpus words are the only source of the model.

pub mod model;

/// The model trained on all corpus words (`data/morph/model.bin`, its hash in `data/morph/model.sha256`).
pub const SHIPPED_MODEL: &[u8] = include_bytes!("../data/morph/model.bin");

use std::collections::{BTreeMap, HashMap};
use std::sync::LazyLock;

use model::{Entry, bare};
pub use model::{Model, ModelError};

/// One analysis, in the form the index holds them: root id, pattern id (0 = none), six affix features.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Analysis {
    /// Root id.
    pub root: u32,
    /// Pattern id.
    pub mp: u32,
    /// Affix feature values.
    pub feats: [u32; 6],
}

const HAMZA: &str = "ءأؤئإ";

/// A candidate before the filter: the analysis and the entry that produced it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    /// The analysis.
    pub analysis: Analysis,
    /// Support of the entry.
    pub support: u32,
    prefix: String,
    suffix: String,
    first: Vec<char>,
    dropped: Vec<char>,
}

/// The hamza variants of a core: every subset of its hamza-like letters written as a bare hamza. None when it has
/// more than four.
fn variants(core: &[char]) -> Vec<Vec<char>> {
    let pos: Vec<usize> = core
        .iter()
        .enumerate()
        .filter(|(_, c)| HAMZA.contains(**c))
        .map(|(i, _)| i)
        .collect();
    if pos.len() > 4 {
        return Vec::new();
    }
    let mut out = Vec::new();
    for mask in 0..(1u32 << pos.len()) {
        let mut s = core.to_vec();
        for (k, &i) in pos.iter().enumerate() {
            if mask >> k & 1 == 1 {
                s[i] = 'ء';
            }
        }
        out.push(s);
    }
    out
}

impl Model {
    /// The model that ships with the app, read from the embedded file at the first call and kept for the process:
    /// every search service opened after (the window's, a reopened one, each test's) shares it. Reading it is the
    /// slow part of opening the search: 26 MB unpacked into maps, about 1.1 s in a debug build.
    ///
    /// # Panics
    /// Never for a built crate: the embedded file is checked by a test.
    #[must_use]
    pub fn shipped() -> &'static Self {
        static SHIPPED: LazyLock<Model> =
            LazyLock::new(|| Model::load(SHIPPED_MODEL).expect("the embedded model is valid"));
        &SHIPPED
    }

    /// (root, pattern) pairs for a stem string, made by matching the pattern templates against the lexicon's roots.
    fn generate(&self, stem: &[char]) -> Vec<(u32, u32)> {
        let mut out = Vec::new();
        let Some(ids) = self.by_len.get(&stem.len()) else {
            return out;
        };
        let text: String = stem.iter().collect();
        for &m in ids {
            let pattern = &self.patterns[&m];
            let mut slots: Vec<char> = Vec::new();
            let mut ok = true;
            for (p, &c) in pattern.iter().zip(stem) {
                if "فعل".contains(*p) {
                    slots.push(c);
                } else if *p != c {
                    ok = false;
                    break;
                }
            }
            if !ok {
                continue;
            }
            let roots: Vec<String> = if !pattern.contains(&'ع') && slots.len() == 2 {
                ['و', 'ي']
                    .iter()
                    .map(|x| format!("{}{}{}", slots[0], x, slots[1]))
                    .collect()
            } else {
                vec![slots.iter().collect()]
            };
            for t in roots {
                if let Some(&rid) = self.root_ids.get(&t)
                    && self.stem_of(rid, m) == text
                {
                    out.push((rid, m));
                }
            }
        }
        out
    }

    /// Every candidate analysis of the word (distinct (root, pattern, features); the entry with the most support).
    #[must_use]
    pub fn candidates(&self, word: &str) -> Vec<Candidate> {
        let w: Vec<char> = word.chars().collect();
        let mut best: BTreeMap<(u32, u32, [u32; 6]), (i64, &Entry)> = BTreeMap::new();
        if w.len() > 40 {
            return Vec::new();
        }
        let mut cache: HashMap<Vec<char>, Vec<(u32, u32)>> = HashMap::new();
        for lp in 0..=self.max_prefix.min(w.len()) {
            let prefix: String = w[..lp].iter().collect();
            let Some(by_suffix) = self.entries.get(&prefix) else {
                continue;
            };
            let max_ls = self.max_suffix.min(w.len().saturating_sub(lp + 1));
            for ls in 0..=max_ls {
                let suffix: String = w[w.len() - ls..].iter().collect();
                let Some(list) = by_suffix.get(&suffix) else {
                    continue;
                };
                let core0 = &w[lp..w.len() - ls];
                if core0.is_empty() {
                    continue;
                }
                for e in list {
                    let mut core = core0.to_vec();
                    if !e.first.is_empty() {
                        if core[0] != e.first[1] {
                            continue;
                        }
                        core[0] = e.first[0];
                    }
                    if !e.dropped.is_empty() {
                        core.push(e.dropped[0]);
                    }
                    for b in variants(&core) {
                        let stems: Vec<(u32, u32)> = {
                            let key: String = b.iter().collect();
                            match self.stem_index.get(&key) {
                                Some(v) if !v.is_empty() => v.clone(),
                                _ => cache
                                    .entry(b.clone())
                                    .or_insert_with(|| self.generate(&b))
                                    .clone(),
                            }
                        };
                        for (r, m) in stems {
                            let key = (r, m, e.feats);
                            let cand = (i64::from(e.support), e);
                            let better = match best.get(&key) {
                                None => true,
                                Some((n, cur)) => {
                                    // more support first, then the smaller (prefix, suffix, first, dropped)
                                    (
                                        -cand.0,
                                        &cand.1.prefix,
                                        &cand.1.suffix,
                                        &cand.1.first,
                                        &cand.1.dropped,
                                    ) < (-*n, &cur.prefix, &cur.suffix, &cur.first, &cur.dropped)
                                }
                            };
                            if better {
                                best.insert(key, cand);
                            }
                        }
                    }
                }
            }
        }
        best.into_iter()
            .map(|((root, mp, feats), (n, e))| Candidate {
                analysis: Analysis { root, mp, feats },
                support: u32::try_from(n).unwrap_or(0),
                prefix: e.prefix.clone(),
                suffix: e.suffix.clone(),
                first: e.first.clone(),
                dropped: e.dropped.clone(),
            })
            .collect()
    }

    fn root_class(&self, root: u32) -> String {
        let t: Vec<char> = self
            .roots
            .get(&root)
            .map_or(Vec::new(), |t| t.chars().collect());
        if t.is_empty() {
            return String::new();
        }
        let mut s: String = t
            .iter()
            .map(|&c| match c {
                'و' => 'w',
                'ي' | 'ى' => 'y',
                'ء' => 'h',
                'ا' => 'a',
                _ => 'x',
            })
            .collect();
        if t.len() == 3 && t[1] == t[2] {
            s.push('D');
        }
        s
    }

    /// The integer features of every candidate of a word (the order of [`Model::candidates`]).
    #[must_use]
    pub fn features(&self, word: &str, cs: &[Candidate]) -> Vec<Vec<i64>> {
        let mut nroot: HashMap<u32, i64> = HashMap::new();
        let mut nstem: HashMap<(u32, u32), i64> = HashMap::new();
        for c in cs {
            *nroot.entry(c.analysis.root).or_default() += 1;
            *nstem.entry((c.analysis.root, c.analysis.mp)).or_default() += 1;
        }
        let join = |f: &[u32; 6]| f.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
        let mkr = cs
            .iter()
            .map(|c| self.count("root", &c.analysis.root.to_string()))
            .max()
            .unwrap_or(0);
        let word_len = i64::try_from(word.chars().count()).unwrap_or(0);
        let len = |n: usize| i64::try_from(n).unwrap_or(0);
        let total = len(cs.len());
        cs.iter()
            .map(|c| {
                let Analysis { root, mp, feats } = c.analysis;
                let rc = self.root_class(root);
                let text: Vec<char> = self
                    .roots
                    .get(&root)
                    .map_or(Vec::new(), |t| t.chars().collect());
                let ks = self.count("stem", &format!("{root},{mp}"));
                let f = join(&feats);
                let mut x = vec![
                    i64::from(ks > 0),
                    ks,
                    self.count("root", &root.to_string()),
                    self.count("pat", &mp.to_string()),
                    self.count("mf", &format!("{mp},{f}")),
                    self.count("f", &f),
                    self.count("rcf", &format!("{rc},{f}")),
                    self.count("rcm", &format!("{rc},{mp}")),
                    i64::from(mp),
                    len(text.len()),
                    len(c.prefix.chars().count()),
                    len(c.suffix.chars().count()),
                    i64::from(c.support),
                    i64::from(!c.first.is_empty()),
                    i64::from(!c.dropped.is_empty()),
                ];
                x.extend(feats.iter().map(|&v| i64::from(v)));
                for (j, &v) in feats.iter().enumerate() {
                    x.push(if v == 0 {
                        -1
                    } else {
                        self.count("mfj", &format!("{mp},{j},{v}"))
                    });
                }
                for i in 0..3 {
                    x.push(text.get(i).map_or(0, |&ch| i64::from(u32::from(ch))));
                }
                x.extend([nroot[&root], nstem[&(root, mp)], total, mkr, word_len]);
                x
            })
            .collect()
    }

    /// The score of a candidate: the base plus the leaf of every tree (fixed point, integers only).
    #[must_use]
    pub fn score(&self, x: &[i64]) -> i64 {
        let mut total = self.base;
        for tree in &self.trees {
            let mut i = 0usize;
            loop {
                let n = tree[i];
                if n.leaf {
                    total += n.value;
                    break;
                }
                i = if x[n.feature as usize] <= i64::from(n.threshold) {
                    n.left as usize
                } else {
                    n.right as usize
                };
            }
        }
        total
    }

    /// The analyses of a word: its candidates whose score reaches the threshold, with their scores; when none does,
    /// those that reach the fallback.
    #[must_use]
    pub fn analyse_scored(&self, word: &str) -> Vec<(Analysis, i64)> {
        let word = bare(word);
        let cs = self.candidates(&word);
        let xs = self.features(&word, &cs);
        let scored: Vec<(Analysis, i64)> = cs
            .iter()
            .zip(&xs)
            .map(|(c, x)| (c.analysis, self.score(x)))
            .collect();
        let kept: Vec<(Analysis, i64)> = scored
            .iter()
            .filter(|(_, s)| *s >= self.threshold)
            .copied()
            .collect();
        if kept.is_empty() {
            scored
                .into_iter()
                .filter(|(_, s)| *s >= self.fallback)
                .collect()
        } else {
            kept
        }
    }

    /// The analyses of a word outside the corpus.
    #[must_use]
    pub fn analyse(&self, word: &str) -> Vec<Analysis> {
        self.analyse_scored(word)
            .into_iter()
            .map(|(a, _)| a)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A model of one root كتب, the patterns فَعَل and فِعَال, and the entries: none, the article with a
    /// feminine ending, and a verb-prefix change.
    fn toy() -> Model {
        let mut m = Model::default();
        m.patterns.insert(586, "فعل".chars().collect());
        m.patterns.insert(969, "فعال".chars().collect());
        m.patterns.insert(1447, "يفعل".chars().collect());
        m.roots.insert(5375, "كتب".into());
        m.root_ids.insert("كتب".into(), 5375);
        m.stems = vec![(5375, 969), (5375, 1447)];
        let mut add = |prefix: &str, suffix: &str, first: &str, dropped: &str, feats: [u32; 6]| {
            m.entries
                .entry(prefix.into())
                .or_default()
                .entry(suffix.into())
                .or_default()
                .push(Entry {
                    feats,
                    prefix: prefix.into(),
                    suffix: suffix.into(),
                    first: first.chars().collect(),
                    dropped: dropped.chars().collect(),
                    support: 10,
                });
            m.max_prefix = m.max_prefix.max(prefix.chars().count());
            m.max_suffix = m.max_suffix.max(suffix.chars().count());
        };
        add("", "", "", "", [0; 6]);
        add("وال", "", "", "", [25, 0, 0, 0, 0, 1]);
        add("", "", "يت", "", [0, 3, 0, 0, 0, 0]);
        add("", "ون", "", "", [0, 0, 31, 0, 0, 0]);
        add("", "ة", "", "", [0, 0, 0, 0, 8, 0]);
        m.index();
        m
    }

    #[test]
    fn hamza_variants_are_every_subset_of_the_hamza_letters() {
        let v = variants(&"سأل".chars().collect::<Vec<_>>());
        let set: Vec<String> = v.iter().map(|c| c.iter().collect()).collect();
        assert_eq!(set, vec!["سأل".to_string(), "سءل".to_string()]);
        assert!(variants(&"أأأأأ".chars().collect::<Vec<_>>()).is_empty());
    }

    #[test]
    fn a_word_with_the_article_gets_the_analysis_of_its_stem() {
        let m = toy();
        let cs = m.candidates("والكتاب");
        assert!(cs.iter().any(|c| c.analysis
            == Analysis {
                root: 5375,
                mp: 969,
                feats: [25, 0, 0, 0, 0, 1]
            }));
    }

    #[test]
    fn the_verb_prefix_letter_is_put_back_before_the_lookup() {
        let m = toy();
        // تكتب = ت in place of the pattern's ي
        let cs = m.candidates("تكتب");
        assert!(
            cs.iter()
                .any(|c| c.analysis.mp == 1447 && c.analysis.feats[1] == 3)
        );
        assert!(m.candidates("ككتب").iter().all(|c| c.analysis.mp != 1447));
    }

    #[test]
    fn a_stem_missing_from_the_lexicon_is_made_from_a_template_and_a_known_root() {
        let m = toy();
        // فعل gives كتب with pattern 586, which is not in the stem list
        let cs = m.candidates("كتب");
        assert!(
            cs.iter()
                .any(|c| c.analysis.mp == 586 && c.analysis.root == 5375)
        );
    }

    #[test]
    fn an_unknown_root_gives_nothing() {
        let m = toy();
        assert!(m.candidates("خرج").is_empty());
    }

    #[test]
    fn every_candidate_is_consistent_with_its_word() {
        let m = toy();
        for word in ["والكتاب", "تكتب", "كتب", "كتابة", "كتبون"] {
            for c in m.candidates(word) {
                let Analysis { root, mp, .. } = c.analysis;
                let mut stem: Vec<char> = m.stem_of(root, mp).chars().collect();
                if !c.first.is_empty() {
                    stem[0] = c.first[1];
                }
                if !c.dropped.is_empty() {
                    stem.pop();
                }
                let joined = format!(
                    "{}{}{}",
                    c.prefix,
                    stem.iter().collect::<String>(),
                    c.suffix
                );
                let w = bare(word);
                // hamza letters may be seated differently in the word
                let same = joined.chars().count() == w.chars().count()
                    && joined
                        .chars()
                        .zip(w.chars())
                        .all(|(a, b)| a == b || (HAMZA.contains(a) && HAMZA.contains(b)));
                assert!(same, "{word}: {joined}");
            }
        }
    }
}
