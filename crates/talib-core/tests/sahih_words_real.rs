//! What scholars say of the weak narrators of the two Sahihs, on the real `content.db` (TALIB_CONTENT_DB).
//! Ignored by default: `cargo test -p talib-core --release --test sahih_words_real -- --ignored`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::Path;

use talib_core::narrators::narrator;
use talib_core::sahih_words::{narrators, sahih_words};

/// The narrator, the book it is about, the words, the scholar and the place of the words.
const EXPECTED: [(i64, i64, &str, &str, &str, i64, i64); 14] = [
    (
        510,
        1,
        "ولم يرو عنه البخاري إلا حديثا واحدا متابعة",
        "ابن حجر",
        "تقريب التهذيب",
        1,
        101,
    ),
    (
        543,
        1,
        "روى له البخاري مقرونا بغيره",
        "المزي",
        "تهذيب الكمال",
        2,
        360,
    ),
    (
        714,
        1,
        "وما له في البخاري سوى حديث واحد مقرون بغيره",
        "ابن حجر",
        "تقريب التهذيب",
        1,
        147,
    ),
    (
        723,
        2,
        "إنما أخرج له مسلم في المتابعات",
        "ابن حجر",
        "تهذيب التهذيب",
        1,
        179,
    ),
    (
        1309,
        2,
        "أخرج له مسلم مقرونا",
        "ابن حجر",
        "تعريف أهل التقديس",
        1,
        164,
    ),
    (
        2094,
        2,
        "روى له مسلم مقرونا بمحمد بن أبي حفصة",
        "المزي",
        "تهذيب الكمال",
        9,
        389,
    ),
    (
        3806,
        2,
        "روى له مسلم مقرونا بغيره",
        "المزي",
        "تهذيب الكمال",
        15,
        332,
    ),
    (
        3868,
        2,
        "روى له مسلم مقرونا بعمرو بن الحارث",
        "المزي",
        "تهذيب الكمال",
        15,
        502,
    ),
    (
        4541,
        2,
        "روى له البخاري في \" الأدب \" ، ومسلم مقرونا بثابت البناني",
        "المزي",
        "تهذيب الكمال",
        20,
        445,
    ),
    (
        4673,
        2,
        "وهو صالح الحديث ، وقد احتج به مسلم . وقال النسائي : ضعيف",
        "الذهبي",
        "تاريخ الإسلام",
        3,
        933,
    ),
    (
        5203,
        2,
        "روى له مسلم مقرونا بغيره",
        "المزي",
        "تهذيب الكمال",
        23,
        584,
    ),
    (
        5347,
        2,
        "وروى له مسلم مقرونا بأبي إسحاق الشيباني",
        "المزي",
        "تهذيب الكمال",
        24,
        288,
    ),
    (
        6876,
        1,
        "ما له في البخاري سوى موضع واحد متابعة",
        "ابن حجر",
        "تقريب التهذيب",
        1,
        1055,
    ),
    (
        7037,
        2,
        "وروى له مسلم مقرونا بغيره",
        "المزي",
        "تهذيب الكمال",
        32,
        140,
    ),
];

#[test]
#[ignore = "needs a content.db"]
fn each_is_in_its_book_at_its_page_and_of_a_weak_narrator() {
    let path = std::env::var("TALIB_CONTENT_DB").expect("TALIB_CONTENT_DB");
    let db = talib_core::content::ContentDb::open(Path::new(&path)).unwrap();
    let conn = db.connection();
    assert_eq!(narrators(), EXPECTED.map(|e| e.0));
    for (id, about, text, scholar, title, part, page) in EXPECTED {
        let words = sahih_words(conn, id).unwrap();
        let [said] = words.as_slice() else {
            panic!("{id}: {words:?}")
        };
        assert_eq!(
            (said.book_id, said.text.as_str(), said.scholar.as_str()),
            (about, text, scholar),
            "{id}"
        );
        let at = &said.source;
        assert_eq!(
            (at.book_title.as_deref(), at.part, at.page),
            (Some(title), Some(part), Some(page)),
            "{id}"
        );
        let grade = narrator(conn, id).unwrap().unwrap().grade;
        let grade = serde_json::to_value(grade).unwrap();
        assert_eq!(grade["grade"], "weak", "{id}: {grade}");
    }
    // who has none
    for id in [63, 396, 1323, 3512, 7] {
        assert_eq!(sahih_words(conn, id).unwrap(), [], "{id}");
    }
}
