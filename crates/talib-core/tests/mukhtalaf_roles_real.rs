//! «الربط بالمخالف» on the real `content.db` (TALIB_CONTENT_DB): which passage of a text is the hadith discussed
//! (`أصل`) and which seems to say otherwise (`مخالف`), or the abrogating (`ناسخ`) and the abrogated (`منسوخ`), is the
//! element the text's markup wraps the passage's `<متن>` in. The types of `hadith_service` agree: a passage of a
//! `مخالف` or a `ناسخ` has a row of type 12 («مخالف») beside its row of type 11 («أصل»), any other passage type 11
//! only; types 13 and 14 are named nowhere and have no row.
//! Ignored by default: `cargo test -p talib-core --release --test mukhtalaf_roles_real -- --ignored --nocapture`.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

use talib_core::services::{PASSAGE_ROLES, service_texts};

fn open() -> rusqlite::Connection {
    let path = std::env::var("TALIB_CONTENT_DB").expect("TALIB_CONTENT_DB");
    talib_core::content::ContentDb::open(Path::new(&path))
        .unwrap()
        .into_connection()
}

/// The types the panel reads for «الربط بالمخالف» (ServicesPanel.vue's TYPES).
const TYPES: [i64; 4] = [11, 12, 13, 14];

/// Sahih al-Bukhari 7 (node 11, Heraclius) has two texts in شرح مشكل الآثار: in the chapter on «إذا هلك كسرى فلا
/// كسرى بعده» (1/444, node 297560) it is the `مخالف` of four `أصل` passages, given by a row of type 12 and its twin of
/// type 11, the text shown once; in the chapter on Heraclius (5/229, node 298046) it is the `أصل`.
#[test]
#[ignore = "needs a content.db"]
fn bukhari_7_is_the_mukhalif_in_one_text_and_the_asl_in_another() {
    let conn = open();
    let texts = service_texts(&conn, 11, &TYPES).unwrap();
    let got: Vec<_> = texts
        .iter()
        .map(|t| {
            let roles: Vec<_> = t.roles.iter().map(|r| (r.link, r.role.as_str())).collect();
            (t.id, t.part, t.page, t.links.clone(), roles)
        })
        .collect();
    assert_eq!(
        got,
        [
            (
                297560,
                Some(1),
                Some(444),
                vec![85000771],
                vec![(85000771, "مخالف")]
            ),
            (
                298046,
                Some(5),
                Some(229),
                vec![85003201],
                vec![(85003201, "أصل")]
            ),
        ]
    );
    let types: Vec<i64> = conn
        .prepare("SELECT type_id FROM hadith_service WHERE hadith_id = 11 AND service_node_id = 297560 ORDER BY seq")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(types, [12, 11], "the مخالف's twin rows");
}

/// Over every row of types 11–14: each passage's role from its text's markup, against the rows' types.
#[test]
#[ignore = "needs a content.db"]
fn the_markup_s_roles_agree_with_the_types() {
    let conn = open();
    let named: Vec<i64> = conn
        .prepare("SELECT id FROM service_type WHERE id IN (13, 14)")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(named, [0_i64; 0], "types 13 and 14 are named");
    // (hadith, node, passage) → the types of its rows
    let mut types_of: BTreeMap<(i64, i64, i64), BTreeSet<i64>> = BTreeMap::new();
    let mut by_type: BTreeMap<i64, usize> = BTreeMap::new();
    let mut stmt = conn
        .prepare(
            "SELECT hadith_id, service_node_id, nullif(reserve, 0), type_id FROM hadith_service
             WHERE type_id IN (11, 12, 13, 14)",
        )
        .unwrap();
    for row in stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, Option<i64>>(2)?,
                r.get::<_, i64>(3)?,
            ))
        })
        .unwrap()
    {
        let (h, n, link, ty) = row.unwrap();
        *by_type.entry(ty).or_default() += 1;
        let link = link.expect("every row of «الربط بالمخالف» names its passage");
        types_of.entry((h, n, link)).or_default().insert(ty);
    }
    assert_eq!(
        by_type.keys().copied().collect::<Vec<_>>(),
        [11, 12],
        "{by_type:?}"
    );
    // the role of each passage of each text, from its markup
    let mut role_of: HashMap<(i64, i64), Option<String>> = HashMap::new();
    let nodes: BTreeSet<i64> = types_of.keys().map(|k| k.1).collect();
    for node in nodes {
        let content: Option<String> = conn
            .query_row("SELECT t(content) FROM node WHERE id = ?1", [node], |r| {
                r.get(0)
            })
            .unwrap();
        let elements = talib_core::markup::parse(content.as_deref().unwrap_or("")).unwrap();
        for e in elements.iter().filter(|e| e.tag == "متن") {
            let Some(link) = e.link().and_then(|l| l.parse::<i64>().ok()) else {
                continue;
            };
            let parent = e.parent.and_then(|p| elements.get(p as usize));
            let role = parent
                .map(|p| p.tag.as_str())
                .filter(|t| PASSAGE_ROLES.contains(t))
                .map(str::to_owned);
            role_of.insert((node, link), role);
        }
    }
    let mut count: BTreeMap<(String, String), usize> = BTreeMap::new();
    for ((_, n, link), types) in &types_of {
        let role = match role_of.get(&(*n, *link)) {
            None => "not in its text".to_owned(),
            Some(None) => "no role".to_owned(),
            Some(Some(r)) => r.clone(),
        };
        let types = types
            .iter()
            .map(i64::to_string)
            .collect::<Vec<_>>()
            .join("+");
        *count.entry((role, types)).or_default() += 1;
    }
    println!("passages by role and types: {count:?}");
    for ((role, types), n) in &count {
        let other_side = role == "مخالف" || role == "ناسخ";
        assert_eq!(
            types == "11+12",
            other_side,
            "{n} passages, role {role}, types {types}"
        );
        assert!(types == "11" || types == "11+12", "{types}");
    }
    let of = |role: &str| -> usize {
        count
            .iter()
            .filter(|((r, _), _)| r == role)
            .map(|(_, n)| n)
            .sum()
    };
    assert_eq!(
        PASSAGE_ROLES.map(of),
        [126_559, 59_683, 24_569, 13_974],
        "passages by role"
    );
    // a matn the markup wraps in no role (812 passages), a link the text lacks (556 passages, 561 rows):
    // no role, type 11 only
    assert_eq!((of("no role"), of("not in its text")), (812, 556));
}
