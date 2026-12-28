//! What our books say of a hadith's soundness, over a small content.db: which line each text gets, and which it must
//! not. The real texts are in `soundness_real.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use rusqlite::{Connection, params};
use talib_core::content::ContentDb;
use talib_core::schema::Schema;
use talib_core::soundness::{Soundness, soundness};
use talib_core::text::{Dictionary, TextCodec};
use tempfile::TempDir;

const NAMES: &str = "إن أحب أسمائكم إلى الله عبد الله وعبد الرحمن";
const BOWL: &str = "كان إذا رفع المائدة قال الحمد لله كثيرا طيبا مباركا";

struct Books {
    conn: Connection,
    codec: TextCodec,
    judgments: i64,
}

impl Books {
    fn new(dir: &TempDir) -> Self {
        let conn = Connection::open(dir.path().join("content.db")).unwrap();
        conn.execute_batch("PRAGMA foreign_keys = OFF").unwrap();
        Schema::load().create(&conn).unwrap();
        let raw = "حدثنا قال رسول الله صلى الله عليه وسلم "
            .repeat(4)
            .into_bytes();
        let codec = TextCodec::new(&Dictionary::from_bytes(raw.clone())).unwrap();
        conn.execute(
            "INSERT INTO _dict (tbl, col, version, sha256, bytes) VALUES ('node', 'content', 1, '', ?1)",
            [&raw],
        )
        .unwrap();
        conn.execute_batch(
            "INSERT INTO book (id, title) VALUES (1, 'صحيح البخاري'), (2, 'صحيح مسلم'), (3, 'سنن أبي داود'),
               (4, 'جامع الترمذي'), (90, 'نصب الراية');
             INSERT INTO judgment_scholar (id, name) VALUES (1, 'الترمذي'), (2, 'الدارقطني'), (3, 'ابن حجر');",
        )
        .unwrap();
        Self {
            conn,
            codec,
            judgments: 0,
        }
    }

    fn node(&mut self, id: i64, book: i64, paragraph: bool, text: &str) {
        let text = self.codec.encode(text).unwrap();
        self.conn
            .execute(
                "INSERT INTO node (id, book_id, parent_id, sibling_ord, is_leaf, is_paragraph, content, part_num, page_num)
                 VALUES (?1, ?2, 0, ?1, 1, ?3, ?4, 1, 5)",
                params![id, book, paragraph, text],
            )
            .unwrap();
    }

    /// A hadith of a book, from its compiler's teacher, in the takhreej group 1.
    fn hadith(&mut self, id: i64, book: i64, number: &str, matn: &str) {
        let text = format!(
            "<راوي ربط=\"1\" نوع=\"شيخ_المصنف\">فلان</راوي> <متن نوع=\"مرفوع\">{matn}</متن>"
        );
        self.node(id, book, true, &text);
        self.conn
            .execute(
                "INSERT INTO hadith (node_id, numbering_print1) VALUES (?1, ?2)",
                params![id, number],
            )
            .unwrap();
        self.conn
            .execute(
                "INSERT INTO takhreej (hadith_id, seq, group_id) VALUES (?1, 1, 1)",
                [id],
            )
            .unwrap();
    }

    /// A scholar's words on a hadith, in a node at the link with the judgment's id.
    fn judge(&mut self, hadith: i64, scholar: i64, node: i64, text: &str) {
        self.judgments += 1;
        let text = self.codec.encode(text).unwrap();
        self.conn
            .execute(
                "INSERT INTO judgment (id, scholar_id, text, link_id) VALUES (?1, ?2, ?3, ?1)",
                params![self.judgments, scholar, text],
            )
            .unwrap();
        self.conn
            .execute(
                "INSERT INTO judgment_hadith (judgment_id, hadith_id) VALUES (?1, ?2)",
                params![self.judgments, hadith],
            )
            .unwrap();
        self.conn
            .execute(
                "INSERT INTO judgment_source (judgment_id, service_node_id, is_hadith_node) VALUES (?1, ?2, ?3)",
                params![self.judgments, node, node == hadith],
            )
            .unwrap();
    }

    fn of(&self, dir: &TempDir, id: i64) -> Soundness {
        let db = ContentDb::open(&dir.path().join("content.db")).unwrap();
        soundness(&db.into_connection(), &[id]).unwrap().remove(0)
    }
}

fn origins(s: &Soundness) -> Vec<(i64, bool)> {
    s.origins
        .iter()
        .map(|o| (o.place.node_id, o.whole))
        .collect()
}

fn rulings(s: &Soundness) -> Vec<(&str, &str)> {
    s.rulings
        .iter()
        .map(|r| (r.scholar_name.as_str(), r.text.as_str()))
        .collect()
}

#[test]
fn a_text_with_the_words_of_a_sahih_has_its_origin_there() {
    let dir = TempDir::new().unwrap();
    let mut b = Books::new(&dir);
    b.hadith(20, 2, "2132", NAMES);
    b.hadith(30, 3, "4949", NAMES);
    b.hadith(
        31,
        3,
        "4950",
        "تسموا بأسماء الأنبياء وأحب الأسماء إلى الله عبد الله وعبد الرحمن وأصدقها حارث وهمام",
    );
    b.judge(30, 2, 30, "والصحيح عن معتمر عن عبد الله");
    // مسلم itself, and not what is in its introduction
    b.hadith(21, 2, "5", NAMES);
    assert!(b.of(&dir, 20).in_sahih && b.of(&dir, 20).origins.is_empty());
    assert!(!b.of(&dir, 21).in_sahih);
    let abu_dawud = b.of(&dir, 30);
    assert_eq!(origins(&abu_dawud), [(20, true)]);
    // a word on a route is only counted, with its sayer
    assert_eq!((rulings(&abu_dawud), abu_dawud.others), (vec![], 1));
    assert_eq!(abu_dawud.others_by.as_deref(), Some("الدارقطني"));
    // a group joins another saying
    assert_eq!(origins(&b.of(&dir, 31)), []);
}

#[test]
fn a_mention_without_the_compilers_chain_is_no_origin() {
    let dir = TempDir::new().unwrap();
    let mut b = Books::new(&dir);
    b.hadith(10, 1, "600", BOWL);
    let mention = b
        .codec
        .encode(&format!("وقال الليث <متن نوع=\"مرفوع\">{BOWL}</متن>"))
        .unwrap();
    b.conn
        .execute("UPDATE node SET content = ?1 WHERE id = 10", [mention])
        .unwrap();
    b.hadith(30, 3, "1", BOWL);
    assert!(!b.of(&dir, 10).in_sahih);
    assert_eq!(origins(&b.of(&dir, 30)), []);
}

#[test]
fn a_favourable_ruling_is_not_shown_alone_when_another_is_against() {
    let dir = TempDir::new().unwrap();
    let mut b = Books::new(&dir);
    b.hadith(40, 4, "1", BOWL);
    b.node(
        90,
        90,
        true,
        &format!("حديث {BOWL} <قول ربط=\"2\">قال ابن حجر إسناده ضعيف</قول>"),
    );
    b.node(91, 90, true, "حديث آخر <قول ربط=\"3\">وقال صححه</قول>");
    b.judge(40, 1, 40, "هذا حديث حسن صحيح");
    b.judge(40, 3, 90, "إسناده ضعيف");
    b.judge(40, 2, 91, "صححه");
    let s = b.of(&dir, 40);
    assert_eq!(
        rulings(&s),
        [("الترمذي", "هذا حديث حسن صحيح"), ("ابن حجر", "إسناده ضعيف")]
    );
    // the one tied to it from a passage on another hadith is counted, not shown
    assert_eq!(s.others, 1);
    assert_eq!(s.rulings[1].source.node_id, 90);
}

#[test]
fn another_routes_ruling_is_told_only_where_nobody_spoke_of_this_one() {
    let dir = TempDir::new().unwrap();
    let mut b = Books::new(&dir);
    b.hadith(40, 4, "3456", BOWL);
    b.hadith(30, 3, "1", BOWL);
    b.hadith(31, 3, "2", BOWL);
    b.hadith(32, 3, "3", NAMES);
    b.judge(40, 1, 40, "هذا حديث حسن صحيح");
    b.judge(31, 2, 31, "المرسل أصح");
    let s = b.of(&dir, 30);
    assert_eq!(rulings(&s), [("الترمذي", "هذا حديث حسن صحيح")]);
    assert_eq!(s.rulings[0].route.as_ref().unwrap().node_id, 40);
    assert_eq!(s.others, 0);
    let spoken_of = b.of(&dir, 31);
    assert_eq!((rulings(&spoken_of), spoken_of.others), (vec![], 1));
    // of the group and of other words
    assert_eq!(
        b.of(&dir, 32),
        Soundness {
            id: 32,
            ..Soundness::default()
        }
    );
}

fn objection(s: &Soundness) -> Option<i64> {
    s.objection.as_ref().map(|at| at.node_id)
}

#[test]
fn criticism_among_the_sayings_only_counted_is_told() {
    let dir = TempDir::new().unwrap();
    let mut b = Books::new(&dir);
    // beside a favourable ruling (الحاكم 52507, 55052): one that is no verdict, and one whose book quotes another hadith
    b.hadith(40, 4, "1", BOWL);
    b.judge(40, 1, 40, "هذا حديث حسن صحيح");
    b.judge(40, 2, 90, "لا يثبته أهل النقل وفي إسناده مقال");
    b.hadith(41, 4, "2", BOWL);
    b.node(91, 90, true, "حديث آخر <قول ربط=\"4\">هذا حديث منكر</قول>");
    b.judge(41, 1, 41, "هذا حديث حسن صحيح");
    b.judge(41, 3, 91, "هذا حديث منكر");
    // no ruling at all
    b.hadith(42, 4, "3", BOWL);
    b.judge(42, 2, 90, "المرسل أصح");
    // no criticism
    b.hadith(43, 4, "4", BOWL);
    b.judge(43, 1, 43, "هذا حديث حسن صحيح");
    b.judge(43, 2, 90, "رجاله ثقات");
    for (id, expected) in [(40, Some(40)), (41, Some(41)), (42, Some(42)), (43, None)] {
        let s = b.of(&dir, id);
        assert_eq!((objection(&s), s.others), (expected, 1), "{id}");
    }
}

#[test]
fn no_caution_is_needed_beside_a_ruling_against() {
    let dir = TempDir::new().unwrap();
    let mut b = Books::new(&dir);
    b.hadith(40, 4, "1", BOWL);
    b.judge(40, 1, 40, "ضعيف");
    b.judge(40, 2, 90, "فيه انقطاع");
    let s = b.of(&dir, 40);
    // bare, but its sayer's own word after his text
    assert_eq!(rulings(&s), [("الترمذي", "ضعيف")]);
    assert_eq!((objection(&s), s.others), (None, 1));
}

#[test]
fn a_bare_word_against_in_anothers_book_is_a_caution_and_not_a_ruling() {
    let dir = TempDir::new().unwrap();
    let mut b = Books::new(&dir);
    b.hadith(40, 4, "1", BOWL);
    b.node(
        90,
        90,
        true,
        &format!("حديث {BOWL} <قول ربط=\"1\">وضعفه</قول>"),
    );
    b.judge(40, 3, 90, "وضعفه");
    let s = b.of(&dir, 40);
    assert_eq!((rulings(&s), s.others), (vec![], 1));
    assert_eq!(objection(&s), Some(40));
}

#[test]
fn criticism_of_a_route_is_told_beside_the_ruling_on_another() {
    let dir = TempDir::new().unwrap();
    let mut b = Books::new(&dir);
    b.hadith(30, 3, "1", BOWL);
    b.hadith(31, 3, "2", BOWL);
    b.hadith(40, 4, "3456", BOWL);
    b.judge(40, 1, 40, "هذا حديث حسن صحيح");
    b.judge(31, 2, 90, "وهم فيه فلان والصواب مرسل");
    let s = b.of(&dir, 30);
    assert_eq!(rulings(&s), [("الترمذي", "هذا حديث حسن صحيح")]);
    assert_eq!((objection(&s), s.others), (Some(31), 0));
}

#[test]
fn a_heading_a_service_text_and_an_unknown_id_are_left_out() {
    let dir = TempDir::new().unwrap();
    let mut b = Books::new(&dir);
    b.hadith(30, 3, "1", NAMES);
    b.node(29, 3, false, "باب الأسماء");
    b.node(90, 90, true, NAMES);
    let conn = ContentDb::open(&dir.path().join("content.db"))
        .unwrap()
        .into_connection();
    let ids: Vec<i64> = soundness(&conn, &[90, 30, 29, 999])
        .unwrap()
        .iter()
        .map(|s| s.id)
        .collect();
    assert_eq!(ids, [30]);
}
