//! The topics offered for the words of a search, on the real `content.db` (TALIB_CONTENT_DB).
//! Ignored by default: `cargo test -p talib-core --release --test named_topics_real -- --ignored`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::Path;

use talib_core::named_topics::TopicIndex;

/// What people look for, and the titles offered: read one by one.
const NAMED: [(&str, &[&str]); 24] = [
    ("بر الوالدين", &["بر الوالدين"]),
    ("باب الغيبة", &["من الأخلاق الذميمة الغيبة"]),
    ("حديث عن الصدق", &["من الأخلاق الحميدة الصدق"]),
    ("عذاب القبر", &["ثبوت عذاب القبر", "التعوذ من عذاب القبر"]),
    ("صيام رمضان", &["صوم رمضان"]),
    ("الصوم", &["الصيام"]),
    ("فضل القرآن", &["فضائل القرآن"]),
    ("القران", &["الكتاب (القرآن)"]),
    ("النية", &["أحكام النية", "فضل النية"]),
    ("الخمر", &["أحكام الخمر", "تحريم الخمر"]),
    (
        "علامات الساعة",
        &["علامات الساعة (الصغرى)", "علامات الساعة (الكبرى)"],
    ),
    ("الإيمان", &["الإيمان"]),
    ("الأيمان", &["الأيمان"]),
    ("النوم", &["آداب النوم"]),
    ("أنس بن مالك", &["مناقب أنس بن مالك"]),
    // a term of the hadith science, a name, another sense, words of many meanings
    ("الحسن", &[]),
    ("الحمى", &[]),
    ("علي", &[]),
    ("على", &[]),
    ("صالح", &[]),
    ("الريح", &[]),
    ("الشعر", &[]),
    // no title is these words
    ("طلب العلم", &[]),
    ("يوم القيامة", &[]),
];

/// The words of hadiths: whoever types them looks for the hadith.
const HADITHS: [&str; 22] = [
    "إنما الأعمال بالنيات",
    "لا يؤمن أحدكم حتى يحب لأخيه",
    "الدين النصيحة",
    "من غشنا فليس منا",
    "الطهور شطر الإيمان",
    "المسلم من سلم المسلمون",
    "كلكم راع",
    "تبسمك في وجه أخيك صدقة",
    "خيركم من تعلم القرآن وعلمه",
    "اتق الله حيثما كنت",
    "لا ضرر ولا ضرار",
    "يسروا ولا تعسروا",
    "الدنيا سجن المؤمن",
    "من حسن إسلام المرء",
    "بني الإسلام على خمس",
    "لا تغضب",
    "الكلمة الطيبة صدقة",
    "من صام رمضان إيمانا واحتسابا",
    "البر حسن الخلق",
    "ازهد في الدنيا",
    "احفظ الله يحفظك",
    "إذا لم تستح فاصنع ما شئت",
];

#[test]
#[ignore = "needs a content.db"]
fn what_is_looked_for_is_offered_its_topic_and_a_hadith_none() {
    let path = std::env::var("TALIB_CONTENT_DB").expect("TALIB_CONTENT_DB");
    let db = talib_core::content::ContentDb::open(Path::new(&path)).unwrap();
    let index = TopicIndex::read(db.connection()).unwrap();
    let offered = |typed: &str| -> Vec<String> {
        let offers = index.named(typed, <[i64]>::len);
        offers.into_iter().map(|o| o.title).collect()
    };
    for (typed, titles) in NAMED {
        assert_eq!(offered(typed), titles, "{typed}");
    }
    for typed in HADITHS {
        assert_eq!(offered(typed), [""; 0], "{typed}");
    }
    let near = |typed: &str| -> Vec<String> {
        let offers = index.near(typed, <[i64]>::len);
        offers.into_iter().map(|o| o.title).collect()
    };
    let clean = near("النظافة من الإيمان");
    assert_eq!(clean[0], "الاهتمام بالنظافة وإزالة الرائحة الكريهة");
    for saying in ["حب الوطن من الإيمان", "الدين المعاملة"] {
        assert_eq!(near(saying), [""; 0], "{saying}");
    }
}
