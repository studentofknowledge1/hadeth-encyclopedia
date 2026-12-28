//! «ذُكر في المتن» on the real `content.db` (TALIB_CONTENT_DB): the rules of `mentions` against 1,047 men and hadiths
//! read by hand (`mentions-labels.tsv`), and how many of all the pairs are of each kind.
//! Ignored by default: `cargo test -p talib-core --release --test mentions_real -- --ignored --nocapture`.

use std::collections::BTreeMap;
use std::path::Path;

use talib_core::mentions::{Kind, PLACEHOLDERS, kind_of};
use talib_core::narrators;

const LABELS: &str = include_str!("mentions-labels.tsv");

fn open() -> rusqlite::Connection {
    let path = std::env::var("TALIB_CONTENT_DB").expect("TALIB_CONTENT_DB");
    talib_core::content::ContentDb::open(Path::new(&path))
        .unwrap()
        .into_connection()
}

#[test]
#[ignore = "needs a content.db"]
fn the_rules_agree_with_what_was_read_by_hand() {
    let conn = open();
    // by sample, and all together: kept right, kept wrong, lost, left out right
    let mut seen: BTreeMap<u32, [u32; 4]> = BTreeMap::new();
    let mut mistakes = Vec::new();
    for line in LABELS.lines().filter(|l| !l.starts_with('#')) {
        let row: Vec<&str> = line.split('\t').collect();
        let [sample, narrator, node, label] = row[..] else {
            panic!("a label of four columns: {line}");
        };
        if label == "?" {
            continue;
        }
        let (narrator, node): (i64, i64) = (narrator.parse().unwrap(), node.parse().unwrap());
        let text: String = conn
            .query_row("SELECT t(content) FROM node WHERE id = ?1", [node], |r| {
                r.get(0)
            })
            .unwrap();
        let kind = kind_of(&text, narrator).expect("the text names him");
        let at = match (kind.is_mention(), label == "M") {
            (true, true) => 0,
            (true, false) => 1,
            (false, true) => 2,
            (false, false) => 3,
        };
        if at == 1 || at == 2 {
            mistakes.push(format!("{node} {narrator}: read {label}, given {kind:?}"));
        }
        for sample in [sample.parse().unwrap(), 0] {
            seen.entry(sample).or_default()[at] += 1;
        }
    }
    for (sample, n) in &seen {
        println!("sample {sample} (0 is all): kept right, kept wrong, lost, left out right {n:?}");
    }
    for m in &mistakes {
        println!("  {m}");
    }
    let [right, wrong, lost, _] = seen[&0];
    assert!(
        wrong * 100 <= (right + wrong) * 5,
        "{wrong} chain men in the tab"
    );
    assert!(
        lost * 100 <= (right + lost) * 2,
        "{lost} mentioned men left out"
    );
}

#[test]
#[ignore = "needs a content.db"]
fn every_man_named_in_a_text_only_has_a_kind() {
    let conn = open();
    let men: Vec<i64> = conn
        .prepare("SELECT id FROM narrator ORDER BY id")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let mut kinds: BTreeMap<Kind, usize> = BTreeMap::new();
    let (mut named, mut with_tab) = (0, 0);
    for id in men {
        let m = narrators::mentions(&conn, id).unwrap();
        assert!(m.mentioned.iter().all(|n| n.kind.is_mention()));
        assert!(m.others.iter().all(|n| !n.kind.is_mention()));
        named += usize::from(!m.mentioned.is_empty() || !m.others.is_empty());
        with_tab += usize::from(!m.mentioned.is_empty());
        for n in m.mentioned.iter().chain(&m.others) {
            *kinds.entry(n.kind).or_default() += 1;
        }
        if PLACEHOLDERS.contains(&id) {
            assert_eq!(m, narrators::Mentions::default());
        }
    }
    println!("{named} men, {with_tab} with a mention: {kinds:?}");
    // 1,745 of 10,216: a rule that changes many of them shows here first. The data has one pair more, «شعبة», a branch, in
    // مسلم 35 (not_names); the other word there, 172858, stands beside a true name of the same man
    let all: usize = kinds.values().sum();
    assert_eq!(all, 10_216);
    assert!(
        (1_650..1_850).contains(&kinds[&Kind::Mentioned]),
        "{kinds:?}"
    );
}
