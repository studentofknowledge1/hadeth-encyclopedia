//! A toy index for the tests of the search and of the Tantivy index.

use crate::search::index::{Analysis, MemIndex, PATTERN_KEY, RowTokens};

/// Tokens: 0 كتب (root 10, no pattern), 1 كاتب (root 10, pattern 3), 2 كتاب (root 10, pattern 4), 3 في, 4 البيت.
/// Rows: 0 "كتب في"; 1 "كاتب في البيت"; 2 "في كتاب"; 3 "كتاب"; 4 "البيت في كتب".
pub fn toy() -> MemIndex {
    let mut ix = MemIndex::default();
    for (id, l, marks) in [
        (0, "كتب", vec!["3:\u{064E}"]),
        (1, "كاتب", vec![]),
        (2, "كتاب", vec![]),
        (3, "في", vec![]),
        (4, "البيت", vec![]),
    ] {
        ix.add_token(id, l, marks.into_iter().map(String::from).collect());
    }
    ix.finish();
    for (t, rows) in [
        (0, vec![0, 4]),
        (1, vec![1]),
        (2, vec![2, 3]),
        (3, vec![0, 1, 2, 4]),
        (4, vec![1, 4]),
    ] {
        ix.token_rows.insert(t, rows);
    }
    ix.keys.insert(10, vec![0, 1, 2]);
    ix.keys.insert(PATTERN_KEY + 3, vec![1]);
    ix.keys.insert(PATTERN_KEY + 4, vec![2]);
    ix.root_rows.insert(10, vec![0, 1, 2, 3, 4]);
    ix.stem_rows.insert((10, 3), vec![1]);
    ix.stem_rows.insert((10, 4), vec![2, 3]);
    let a = |mp| Analysis {
        root: 10,
        mp,
        feats: [0; 6],
    };
    ix.analyses.insert("كاتب".into(), vec![a(3)]);
    ix.analyses.insert("كتب".into(), vec![a(0)]);
    ix.analyses.insert("كتاب".into(), vec![a(4)]);
    let rt = |ids: &[u32]| {
        let ends: Vec<u32> = (1..=ids.len() as u32).collect();
        RowTokens {
            token_ids: ids.to_vec(),
            ends,
            positions: (1..=ids.len() as i32).collect(),
        }
    };
    for (r, ids) in [
        (0, vec![0, 3]),
        (1, vec![1, 3, 4]),
        (2, vec![3, 2]),
        (3, vec![2]),
        (4, vec![4, 3, 0]),
    ] {
        ix.row_tokens.insert(r, rt(&ids));
    }
    ix
}
