//! The shipped model gives, bit for bit, what the reference that trained it gave (golden file: every candidate's
//! analysis, features and score).

use serde_json::Value;
use talib_core::morph::Model;

#[test]
fn the_shipped_model_matches_its_hash_and_golden_file() {
    use sha2::{Digest, Sha256};
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/data/morph");
    let want = std::fs::read_to_string(format!("{dir}/model.sha256")).unwrap();
    let got: String = Sha256::digest(talib_core::morph::SHIPPED_MODEL)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(got, want.trim(), "data/model.sha256");
    let m = Model::shipped();
    let golden: Value =
        serde_json::from_str(&std::fs::read_to_string(format!("{dir}/golden.json")).unwrap())
            .unwrap();
    assert_eq!(golden["threshold"].as_i64().unwrap(), m.threshold);
    assert_eq!(golden["fallback"].as_i64().unwrap(), m.fallback);
    let mut n = 0;
    for w in golden["words"].as_array().unwrap() {
        let word = w["word"].as_str().unwrap();
        let cs = m.candidates(word);
        let xs = m.features(word, &cs);
        let want = w["candidates"].as_array().unwrap();
        assert_eq!(cs.len(), want.len(), "{word}");
        for ((c, x), g) in cs.iter().zip(&xs).zip(want) {
            let a: Vec<i64> = g["analysis"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_i64().unwrap())
                .collect();
            let mut got = vec![i64::from(c.analysis.root), i64::from(c.analysis.mp)];
            got.extend(c.analysis.feats.iter().map(|&f| i64::from(f)));
            assert_eq!(got, a, "{word}: analysis");
            let f: Vec<i64> = g["features"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_i64().unwrap())
                .collect();
            assert_eq!(x, &f, "{word}");
            assert_eq!(m.score(x), g["score"].as_i64().unwrap(), "{word}");
            n += 1;
        }
    }
    assert!(n > 1000, "{n} candidates");
}
