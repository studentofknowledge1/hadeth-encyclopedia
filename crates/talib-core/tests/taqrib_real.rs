//! The Taqrib grades on the real `content.db` (TALIB_CONTENT_DB): how many of Ibn Hajar's wordings find a grade, and
//! the wordings left without one, the most common first, for review; and the narrators Ibn Hajar calls weak in his
//! own hadith judgments, derived again and checked against `taqrib::WEAK_IN_HIS_JUDGMENTS`; and the decisions by id
//! (`taqrib::DECIDED_BY_ID`), which change their seventeen narrators and no other.
//! Ignored by default: `cargo test -p talib-core --release --test taqrib_real -- --ignored --nocapture`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use talib_core::taqrib::{
    DECIDED_BY_ID, Grade, Verdict, WEAK_IN_HIS_JUDGMENTS, WORDS_IN_THE_ENTRY, fold, his_words,
    verdict, verdict_by_lists, verdict_for, verdicts_of,
};

fn open() -> rusqlite::Connection {
    let path = std::env::var("TALIB_CONTENT_DB").expect("TALIB_CONTENT_DB");
    talib_core::content::ContentDb::open(Path::new(&path))
        .unwrap()
        .into_connection()
}

#[test]
#[ignore = "needs a content.db"]
fn nearly_every_wording_of_ibn_hajar_finds_a_grade() {
    let conn = open();
    // one row a narrator: the colour is the app's, with the decisions by name and the «وهو ضعيف» list
    let rows: Vec<(i64, String, Option<String>)> = conn
        .prepare("SELECT id, rank_ibn_hajar, tabaqa FROM narrator WHERE is_narrator = 1 AND rank_ibn_hajar <> ''")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let mut by_grade: BTreeMap<String, i64> = BTreeMap::new();
    let mut left: BTreeMap<String, i64> = BTreeMap::new();
    let total = i64::try_from(rows.len()).unwrap();
    for (id, text, tabaqa) in &rows {
        let v = verdict_for(*id, Some(text), None, tabaqa.as_deref());
        *by_grade.entry(format!("{:?}", v.grade)).or_default() += 1;
        if v.grade == Grade::None {
            *left.entry(text.clone()).or_default() += 1;
        }
    }
    let graded = total - by_grade.get("None").copied().unwrap_or(0);
    println!("narrators with Ibn Hajar's words: {total}; graded {graded}");
    for (g, n) in &by_grade {
        println!("  {g}: {n}");
    }
    let mut left: Vec<_> = left.into_iter().collect();
    left.sort_by_key(|a| std::cmp::Reverse(a.1));
    for (text, n) in left.iter().take(40) {
        println!("  {n} {text}");
    }
    // the ungraded are wordings that quote another critic or give no grade at all (about 3%)
    assert!(graded * 100 >= total * 95, "{graded} of {total}");
}

/// Ibn Hajar's id among the judging scholars.
const IBN_HAJAR: i64 = 15074;

/// Matches the derivation finds that a reading by hand dropped: (narrator, judgment, why).
const NOT_HIM: [(i64, i64, &str); 2] = [
    (
        5698,
        55741,
        "«محمد بن عبد الرحمن السهمي» (Lisan: عن حصين، ضعفه ابن معين) is not the Taqrib's الطفاوي the data links",
    ),
    (
        6248,
        90603,
        "«معاوية بن يحيى وهو ضعيف»: the Taqrib's ضعيف is his namesake الصدفي, «غلط من خلطه بالذي قبله»",
    ),
];

/// The words that call the man named right before them weak, folded (see `taqrib::fold`): «وهو ضعيف»، «فلان ضعيف»،
/// «ضعيف ومدلس». Not «فيه ضعف», lighter, which alone he says of طلحة بن يحيى (3005, of one variant against the
/// majority's), أبو المنيب (4180) and صالح بن رستم (2849).
const WEAK_WORDS: [&str; 1] = [" ضعيف "];

/// A name Ibn Hajar writes that is none of the man's name forms in the data: «أبو إسماعيل الملائي» (judgment 496042)
/// for أبو إسرائيل إسماعيل بن خليفة الملائي (654).
const EXTRA_FORMS: [(i64, &str); 1] = [(654, "ابو اسماعيل الملائي")];

/// One match: a narrator of the judgment's chains whose name stands right before the words that call him weak.
struct Match {
    narrator: i64,
    judgment: i64,
    form: String,
    text: String,
}

/// Ibn Hajar's judgments that call a man of their hadiths' chains weak in his own words, the man named right before
/// them by one of his names or name forms; only men the Taqrib puts in rank 4 or 5 («صدوق …»).
fn derive(conn: &rusqlite::Connection) -> Vec<Match> {
    let judgments: Vec<(i64, String)> = conn
        .prepare("SELECT id, t(text) FROM judgment WHERE scholar_id = ?1 ORDER BY id")
        .unwrap()
        .query_map([IBN_HAJAR], |r| {
            Ok((
                r.get(0)?,
                r.get::<_, Option<String>>(1)?.unwrap_or_default(),
            ))
        })
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let mut chain = conn
        .prepare(
            "SELECT DISTINCT n.narrator_id FROM judgment_hadith jh JOIN hadith_isnad hi ON hi.hadith_id = jh.hadith_id
             JOIN isnad_narrator n ON n.isnad_id = hi.isnad_id WHERE jh.judgment_id = ?1",
        )
        .unwrap();
    let mut man = conn
        .prepare(
            "SELECT name, short_name, fame_name, kunya, laqab, rank_ibn_hajar, rank_dhahabi, tabaqa FROM narrator
             WHERE id = ?1",
        )
        .unwrap();
    let mut forms = conn
        .prepare("SELECT text, text_shape FROM narrator_name_form WHERE narrator_id = ?1")
        .unwrap();
    let mut out = Vec::new();
    for (judgment, text) in judgments {
        let s = fold(&text);
        // what stands before each word of weakness, without «وهو»
        let mut befores = Vec::new();
        for word in WEAK_WORDS {
            for (at, _) in s.match_indices(word) {
                let before = &s[..=at];
                let before = before
                    .strip_suffix(" وهو ")
                    .or_else(|| before.strip_suffix(" هو "))
                    .map_or(before.to_owned(), |b| format!("{b} "));
                befores.push(before);
            }
        }
        if befores.is_empty() {
            continue;
        }
        let ids: Vec<i64> = chain
            .query_map([judgment], |r| r.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        // each man of the chains with his Taqrib rank and his names, folded
        let mut men: Vec<(i64, Option<u8>, BTreeSet<String>)> = Vec::new();
        for id in ids {
            let Ok(row) = man.query_row([id], |r| {
                (0..8)
                    .map(|i| r.get::<_, Option<String>>(i))
                    .collect::<rusqlite::Result<Vec<_>>>()
            }) else {
                continue;
            };
            let rank = verdict(row[5].as_deref(), row[6].as_deref(), row[7].as_deref()).rank;
            let mut names: BTreeSet<String> = BTreeSet::new();
            for (i, n) in row[..5].iter().enumerate() {
                let Some(n) = n else { continue };
                // the kunya may list several, «أبو أرطأة ، أبو الحجاج»
                let parts: Vec<&str> = if i == 3 {
                    n.split('،').collect()
                } else {
                    vec![n]
                };
                names.extend(parts.into_iter().map(|p| fold(p).trim().to_owned()));
            }
            let rows: Vec<(Option<String>, Option<String>)> = forms
                .query_map([id], |r| Ok((r.get(0)?, r.get(1)?)))
                .unwrap()
                .map(Result::unwrap)
                .collect();
            for (a, b) in rows {
                names.extend(
                    [a, b]
                        .into_iter()
                        .flatten()
                        .map(|f| fold(&f).trim().to_owned()),
                );
            }
            names.extend(
                EXTRA_FORMS
                    .iter()
                    .filter(|(n, _)| *n == id)
                    .map(|(_, f)| (*f).to_owned()),
            );
            names.retain(|n| !n.is_empty());
            men.push((id, rank, names));
        }
        for before in &befores {
            // the longest of each man's names the text has right before the words, unless it is a father's name there
            // («سعيد بن سماك», «عبد الله بن مصعب الزبيري»)
            let found: Vec<(i64, Option<u8>, &String)> = men
                .iter()
                .filter_map(|(id, rank, names)| {
                    let (form, rest) = names
                        .iter()
                        .filter_map(|n| {
                            [format!(" {n} "), format!(" و{n} ")]
                                .iter()
                                .find_map(|f| before.strip_suffix(f.as_str()))
                                .map(|rest| (n, rest))
                        })
                        .max_by_key(|(n, _)| n.len())?;
                    let father = [" بن", " ابن", " بنت"].iter().any(|w| rest.ends_with(w));
                    (!father).then_some((*id, *rank, form))
                })
                .collect();
            let Some(longest) = found.iter().map(|f| f.2.len()).max() else {
                continue;
            };
            let best: Vec<_> = found.iter().filter(|f| f.2.len() == longest).collect();
            // two men of the chains bear the name: which one he means is not known («إسماعيل ضعيف»)
            let [(id, rank, form)] = best[..] else {
                continue;
            };
            if matches!(rank, Some(4 | 5)) {
                out.push(Match {
                    narrator: *id,
                    judgment,
                    form: (*form).clone(),
                    text: text.clone(),
                });
            }
        }
    }
    out
}

/// The «وهو ضعيف» list is what the data gives: every narrator of rank 4 or 5
/// Ibn Hajar calls weak in a chain he grades, but those a reading by hand dropped, is in it, with a judgment that is
/// one of its matches.
#[test]
#[ignore = "needs a content.db"]
fn the_men_ibn_hajar_calls_weak_in_his_judgments_are_those_of_the_list() {
    let conn = open();
    let dropped: BTreeSet<(i64, i64)> = NOT_HIM.iter().map(|&(n, j, _)| (n, j)).collect();
    let mut found: BTreeMap<i64, BTreeSet<i64>> = BTreeMap::new();
    for m in derive(&conn) {
        let name: String = conn
            .query_row(
                "SELECT name || ' | ' || coalesce(rank_ibn_hajar, '') FROM narrator WHERE id = ?1",
                [m.narrator],
                |r| r.get(0),
            )
            .unwrap();
        let kept = !dropped.contains(&(m.narrator, m.judgment));
        println!(
            "{}\t{name}\t{}\t[{}]\t{}\t{}",
            m.narrator,
            m.judgment,
            m.form,
            if kept { "" } else { "dropped" },
            m.text
        );
        if kept {
            found.entry(m.narrator).or_default().insert(m.judgment);
        }
    }
    let listed: BTreeMap<i64, i64> = WEAK_IN_HIS_JUDGMENTS.iter().copied().collect();
    let missing: Vec<_> = found.keys().filter(|n| !listed.contains_key(n)).collect();
    let extra: Vec<_> = listed
        .iter()
        .filter(|(n, j)| !found.get(n).is_some_and(|js| js.contains(j)))
        .collect();
    assert!(
        missing.is_empty() && extra.is_empty(),
        "not in the list: {missing:?}; in the list without its evidence: {extra:?}"
    );
}

/// A verdict's grade and rank.
type GradeRank = (Grade, Option<u8>);

/// A narrator's id, Ibn Hajar's words, al-Dhahabi's words and his tabaqa.
type NarratorWords = (i64, Option<String>, Option<String>, Option<String>);

/// The decisions by id (`taqrib::DECIDED_BY_ID`): each
/// narrator, his Taqrib words (folded), the (grade, rank) the words gave before and the one decided. Written out here
/// again, apart from the table, so the table cannot grow or drift unseen.
const DECIDED: [(i64, &str, GradeRank, GradeRank); 17] = [
    (
        1827,
        "صدوق ربما خالف",
        (Grade::Lesser, Some(5)),
        (Grade::Saduq, Some(5)),
    ),
    (
        2725,
        "صدوق ربما خالف",
        (Grade::Lesser, Some(5)),
        (Grade::Saduq, Some(5)),
    ),
    (
        2872,
        "صدوق ربما خالف",
        (Grade::Lesser, Some(5)),
        (Grade::Saduq, Some(5)),
    ),
    (
        3259,
        "صدوق ربما خالف",
        (Grade::Lesser, Some(5)),
        (Grade::Saduq, Some(5)),
    ),
    (
        4314,
        "صدوق ربما خالف",
        (Grade::Lesser, Some(5)),
        (Grade::Saduq, Some(5)),
    ),
    (
        5178,
        "صدوق ربما خالف",
        (Grade::Lesser, Some(5)),
        (Grade::Saduq, Some(5)),
    ),
    (
        9013,
        "صدوق ربما خالف",
        (Grade::Lesser, Some(5)),
        (Grade::Saduq, Some(5)),
    ),
    (
        4294,
        "صدوق اكثر الروايه عن الضعفاء والمجاهيل فضعف بسبب ذلك حتي نسبه ابن نمير الي الكذب وقد وثقه ابن معين",
        (Grade::Lesser, Some(5)),
        (Grade::Saduq, Some(5)),
    ),
    (
        1227,
        "كذبه الشعبي في رايه ورمي بالرفض وفي حديثه ضعف",
        (Grade::Rejected, Some(12)),
        (Grade::Weak, Some(8)),
    ),
    (
        6975,
        "ضعيف ويقال ان حماد بن زيد كذبه",
        (Grade::Rejected, Some(12)),
        (Grade::Weak, Some(8)),
    ),
    (
        2705,
        "ضعيف جدا",
        (Grade::Rejected, Some(10)),
        (Grade::Weak, Some(10)),
    ),
    (
        10880,
        "ضعيف جدا",
        (Grade::Rejected, Some(10)),
        (Grade::Weak, Some(10)),
    ),
    (
        8694,
        "متروك الحديث عن الزهري لين في غيره",
        (Grade::Rejected, Some(10)),
        (Grade::Weak, Some(10)),
    ),
    (
        3458,
        "ضعفه احمد وقال ابن معين لا باس به",
        (Grade::Saduq, Some(5)),
        (Grade::Lesser, Some(6)),
    ),
    (
        10967,
        "ضعفه ابو زرعه ومشاه احمد",
        (Grade::Weak, Some(8)),
        (Grade::Lesser, Some(6)),
    ),
    (
        3662,
        "متروك اتهمه بالكذب ابو داود وغيره",
        (Grade::Rejected, Some(10)),
        (Grade::Rejected, Some(11)),
    ),
    (
        2837,
        "وثقه ابن معين والنسائي واغرب ابن عبد البر فقال لا يحتج به",
        (Grade::Weak, Some(8)),
        (Grade::None, None),
    ),
];

#[test]
#[ignore = "needs a content.db"]
fn the_decisions_by_id_change_these_seventeen_narrators_and_no_other() {
    let conn = open();
    let rows: Vec<NarratorWords> = conn
        .prepare("SELECT id, rank_ibn_hajar, rank_dhahabi, tabaqa FROM narrator ORDER BY id")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    // every narrator whose verdict the decisions change: (id, his words, before, after)
    let mut changed = Vec::new();
    for (id, h, d, t) in &rows {
        let (h, d, t) = (h.as_deref(), d.as_deref(), t.as_deref());
        let before = verdict_by_lists(*id, h, d, t);
        let after = verdict_for(*id, h, d, t);
        if after != before {
            changed.push((
                *id,
                fold(h.unwrap_or_default()).trim().to_owned(),
                (before.grade, before.rank),
                (after.grade, after.rank),
            ));
        }
    }
    let expected: Vec<_> = {
        let mut e: Vec<_> = DECIDED
            .iter()
            .map(|&(id, words, before, after)| (id, words.to_owned(), before, after))
            .collect();
        e.sort_by_key(|x| x.0);
        e
    };
    assert_eq!(changed, expected);
    let mut table: Vec<_> = DECIDED_BY_ID
        .iter()
        .map(|&(id, g, r)| (id, (g, r)))
        .collect();
    table.sort_by_key(|x| x.0);
    let decided: Vec<_> = expected
        .iter()
        .map(|&(id, _, _, after)| (id, after))
        .collect();
    assert_eq!(table, decided);
}

/// An entry's text without its tags and its cross references («[ 2841 ]»), folded.
fn entry_text(markup: &str) -> String {
    let mut out = String::new();
    let mut depth = 0;
    for c in markup.chars() {
        match c {
            '<' | '[' => {
                depth += 1;
                out.push(' ');
            }
            '>' | ']' if depth > 0 => depth -= 1,
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    fold(&out)
}

#[test]
#[ignore = "needs a content.db"]
fn the_words_of_the_entries_are_in_them_and_the_column_has_none() {
    let conn = open();
    for (id, node, words) in WORDS_IN_THE_ENTRY {
        let column: Option<String> = conn
            .query_row(
                "SELECT rank_ibn_hajar FROM narrator WHERE id = ?1",
                [id],
                |r| r.get(0),
            )
            .unwrap();
        assert!(
            column.is_none_or(|w| w.trim().is_empty()),
            "{id} has words in the data now"
        );
        let (title, text): (String, String) = conn
            .query_row(
                "SELECT b.title, t(n.content) FROM node n JOIN book b ON b.id = n.book_id WHERE n.id = ?1",
                [node],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(title, "تقريب التهذيب", "{id}");
        let text = entry_text(&text);
        assert!(text.contains(&fold(words)), "{id}: «{words}» in {text}");
        assert_ne!(
            verdict_for(id, Some(words), None, None).grade,
            Grade::None,
            "{id}: «{words}»"
        );
    }
}

/// Narrators whose entry has a passage marked as Ibn Hajar's rank that is no rank of theirs, read by hand: (id, why).
const MARKED_BUT_NO_RANK: [(i64, &str); 7] = [
    (4362, "«متأخر عن الذي قبله»: his time"),
    (6777, "«من السابعة»: his tabaqa"),
    (9943, "«متأخر، من شيوخ أبي الشيخ»: his time"),
    (
        10374,
        "«ذكره ابن حبان في الثقات … فوهم، هو هو»: the man before him",
    ),
    (
        11378,
        "«هو أنس بن مالك … صحابي معروف»: the شيخ himself; his uncle is not named",
    ),
    (
        16103,
        "«مالك بن عبادة الغافقي، الصحابي»: another man he may be",
    ),
    (
        16128,
        "«منكر الحديث» of أبو حفص الأعشى; that he is this أبو يوسف is only reported",
    ),
];

#[test]
#[ignore = "needs a content.db"]
fn no_man_with_an_entry_in_the_taqrib_is_said_to_be_missing_from_it_nor_his_rank_left_out() {
    let conn = open();
    let rows: Vec<(i64, Option<String>, String)> = conn
        .prepare(
            "SELECT s.narrator_id, p.rank_ibn_hajar, t(n.content) FROM narrator_biography_source s
             JOIN node n ON n.id = s.service_node_id JOIN book b ON b.id = n.book_id
             JOIN narrator p ON p.id = s.narrator_id WHERE b.title = 'تقريب التهذيب' ORDER BY s.narrator_id",
        )
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let left: BTreeSet<i64> = rows
        .iter()
        .filter(|(id, words, text)| {
            text.contains("نوع=\"ابن_حجر\"")
                && his_words(*id, words.clone()).is_none_or(|w| w.trim().is_empty())
        })
        .map(|(id, _, _)| *id)
        .collect();
    let known: BTreeSet<i64> = MARKED_BUT_NO_RANK.iter().map(|&(id, _)| id).collect();
    assert_eq!(left, known);
    let ids: Vec<i64> = rows.iter().map(|r| r.0).collect();
    for v in verdicts_of(&conn, &ids).unwrap() {
        assert_ne!(v.verdict, Verdict::NONE, "{}", v.id);
    }
}
