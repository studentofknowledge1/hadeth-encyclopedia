//! Who said the 300 sayings whose critic the data does not name. Each
//! of them has one `critic_say_critic` row, with critic 0, "none", set nowhere else. The source passage says
//! whose words they are, so the program names the
//! speaker when it reads them: by the saying for the 21 whose text names another scholar or nobody, and otherwise by
//! the source's book, whose author speaks (his own grade, his note, his ruling). `content.db` is not changed, and the
//! screens mark each such name as the program's, not the data's.
//!
//! All 300 are kept, each under its speaker with its reference; the 7 of Lisan al-Mizan
//! that name nobody go under «قائل غير معيَّن», last.

use serde::Serialize;

/// The critic id the data gives the 300 sayings (no critic row has it).
pub const UNNAMED: i64 = 0;

/// Who speaks in a saying the data gives no critic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Speaker {
    /// Scholars with critic rows (their names are the rows' `scholar_name`).
    Critics(&'static [i64]),
    /// A book's author who is a narrator but has no critic row: his name is the narrator's.
    Narrator(i64),
    /// A scholar the text names who has no critic row; the name as the text gives it (a narrator of that name could
    /// not be told apart from others of the same name with certainty).
    Name(&'static str),
    /// Nobody can be named: «قائل غير معيَّن».
    Nobody,
}

/// What the program took the speaker from: what the screen's mark says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Inferred {
    /// The source's book: its author speaks.
    Book,
    /// The saying's text names the scholar.
    Text,
}

/// The sayings whose speaker is not the book's author: (saying, speaker, what tells): (b) another scholar
/// named in the text, (c) nobody named.
pub const BY_SAYING: [(i64, Speaker, &str); 21] = [
    // (b) another scholar named in the text, with a critic row
    (
        153277,
        Speaker::Critics(&[112145, 148690]),
        "الكاشف quotes ابن سعد and ابن الكلبي",
    ),
    (
        128435,
        Speaker::Critics(&[144403]),
        "تقريب التهذيب: «قال ابن عساكر: …»",
    ),
    (
        162187,
        Speaker::Critics(&[113664]),
        "تقريب التهذيب: «قال أبو حاتم: …»",
    ),
    (
        165021,
        Speaker::Critics(&[145029]),
        "الكاشف quotes الزبير (بن بكار)",
    ),
    (
        91399,
        Speaker::Critics(&[145166]),
        "الإصابة quotes ابن السكن",
    ),
    (
        167303,
        Speaker::Critics(&[111213]),
        "تهذيب الكمال quotes أحمد بن حنبل through البيكندي and his son",
    ),
    (
        78742,
        Speaker::Critics(&[143269]),
        "لسان الميزان quotes ابن عدي",
    ),
    (
        116671,
        Speaker::Critics(&[143269]),
        "الكامل's words of ابن عدي quoted",
    ),
    (
        166713,
        Speaker::Critics(&[143269]),
        "لسان الميزان quotes ابن عدي",
    ),
    (
        94588,
        Speaker::Critics(&[140544]),
        "لسان الميزان cites ثقات ابن حبان",
    ),
    (
        115901,
        Speaker::Critics(&[143406]),
        "إكمال تهذيب الكمال cites كتاب العقيلي",
    ),
    // (b) another scholar named in the text, with no critic row
    (
        167213,
        Speaker::Name("يحيى بن أيوب"),
        "إكمال تهذيب الكمال: «وقال يحيى بن أيوب: …»; several narrators bear the name",
    ),
    (
        136614,
        Speaker::Name("ابن طاهر"),
        "لسان الميزان: «وذكر ابن طاهر في تكملة الإكمال …»",
    ),
    (
        55105,
        Speaker::Name("أبو رجاء محمد بن حمدويه المروزي"),
        "تهذيب الكمال: «وقال أبو رجاء محمد بن حمدويه المروزي: …»",
    ),
    // (c) لسان الميزان: a critic's saying that neither the text nor the passage before it names (al-Dhahabi's Mizan
    // or Ibn Hajar's additions)
    (99446, Speaker::Nobody, "لسان الميزان, no name"),
    (108235, Speaker::Nobody, "لسان الميزان, no name"),
    (109334, Speaker::Nobody, "لسان الميزان, no name"),
    (168903, Speaker::Nobody, "لسان الميزان, no name"),
    (168939, Speaker::Nobody, "لسان الميزان, no name"),
    (168956, Speaker::Nobody, "لسان الميزان, no name"),
    (168983, Speaker::Nobody, "لسان الميزان, no name"),
];

/// The other sayings, by the source's book: (book, its author). On the sayings of
/// these books that have a critic, the author's own elements go to his critic row in 1,385 of 1,518 cases.
pub const BY_BOOK: [(i64, Speaker); 21] = [
    // ابن حجر
    (51, Speaker::Critics(&[221280])),  // تقريب التهذيب
    (47, Speaker::Critics(&[221280])),  // الإصابة في تمييز الصحابة
    (53, Speaker::Critics(&[221280])),  // لسان الميزان
    (49, Speaker::Critics(&[221280])),  // تهذيب التهذيب
    (59, Speaker::Critics(&[221280])),  // تعريف أهل التقديس
    (55, Speaker::Critics(&[221280])),  // تعجيل المنفعة
    (50, Speaker::Critics(&[143422])),  // الكاشف: الذهبي
    (62, Speaker::Critics(&[143422])),  // سير أعلام النبلاء: الذهبي
    (57, Speaker::Critics(&[143422])),  // تاريخ الإسلام: الذهبي
    (48, Speaker::Critics(&[118568])),  // تهذيب الكمال: المزي
    (54, Speaker::Critics(&[143269])),  // الكامل في الضعفاء: ابن عدي
    (52, Speaker::Critics(&[171894])),  // إكمال تهذيب الكمال: مغلطاي
    (56, Speaker::Critics(&[140544])),  // الثقات: ابن حبان
    (810, Speaker::Critics(&[291727])), // الأعلام: الزركلي
    (82, Speaker::Critics(&[143272])),  // تاريخ بغداد: الخطيب البغدادي
    (60, Speaker::Critics(&[192731])),  // تحفة التحصيل: أبو زرعة العراقي
    (61, Speaker::Critics(&[112698])),  // الجرح والتعديل: ابن أبي حاتم
    (58, Speaker::Critics(&[224159])),  // الكواكب النيرات: ابن الكيال
    (9, Speaker::Critics(&[145136])),   // مسند الدارمي: الدارمي
    // (d) authors who are narrators with no critic row
    (947, Speaker::Narrator(22659)), // المنهل الصافي: يوسف بن تغري بردي
    (948, Speaker::Narrator(22658)), // خلاصة الأثر: المحبي
];

/// The speaker of a saying the data gives no critic, and what the program took him from: by the saying first, then by
/// the book of its source. `None` when neither knows it (a saying outside the 300, or one without a source).
#[must_use]
pub fn speaker(say_id: i64, book_id: Option<i64>) -> Option<(Speaker, Option<Inferred>)> {
    if let Some(&(_, s, _)) = BY_SAYING.iter().find(|(id, _, _)| *id == say_id) {
        let from = (s != Speaker::Nobody).then_some(Inferred::Text);
        return Some((s, from));
    }
    let book = book_id?;
    BY_BOOK
        .iter()
        .find(|(b, _)| *b == book)
        .map(|&(_, s)| (s, Some(Inferred::Book)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saying_named_in_its_text_comes_before_its_book() {
        // 162187 is in تقريب التهذيب (Ibn Hajar's book) but quotes Abu Hatim
        assert_eq!(
            speaker(162187, Some(51)),
            Some((Speaker::Critics(&[113664]), Some(Inferred::Text)))
        );
        assert_eq!(
            speaker(155871, Some(51)),
            Some((Speaker::Critics(&[221280]), Some(Inferred::Book)))
        );
        assert_eq!(speaker(99446, Some(53)), Some((Speaker::Nobody, None)));
        assert_eq!(
            speaker(167165, Some(948)),
            Some((Speaker::Narrator(22658), Some(Inferred::Book)))
        );
        assert_eq!(speaker(1, Some(1)), None);
        assert_eq!(speaker(1, None), None);
    }

    #[test]
    fn each_saying_and_book_is_in_its_table_once() {
        let mut says: Vec<_> = BY_SAYING.iter().map(|r| r.0).collect();
        says.sort_unstable();
        says.dedup();
        assert_eq!(says.len(), BY_SAYING.len());
        let mut books: Vec<_> = BY_BOOK.iter().map(|r| r.0).collect();
        books.sort_unstable();
        books.dedup();
        assert_eq!(books.len(), BY_BOOK.len());
    }
}
