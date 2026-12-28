//! The window's filter of a list by its text (`app/ui/src/arabic.ts`: `fold`, `filterBy`), for a list the server
//! filters and pages (a scholar's verdicts): the same rule, so that a list filtered here finds what the window's own
//! filter found. The letters as a reader compares them: no harakat or tatweel, one form of alef, ya and ta marbuta,
//! then lower case; an item is found when every word typed occurs in its folded text.
//!
//! Kept to the window's rule to the letter, its quirks included: the range it drops, U+064B to U+0670, also holds the
//! Arabic digits (٠ to ٩) and ٪ ٫ ٬ ٭ ٮ ٯ; its words are split at what JavaScript's `\s` matches. The real-data test
//! `judgments_real` holds the two to the same answer by running `arabic.ts` itself.

/// The text folded as the window folds it (`fold` of `arabic.ts`).
#[must_use]
pub fn fold(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    // whether a letter may have a lower case other than ASCII's: Arabic has none, nor its punctuation
    let mut cased = false;
    for c in s.chars() {
        match c {
            'أ' | 'إ' | 'آ' | 'ٱ' => out.push('ا'),
            'ى' => out.push('ي'),
            'ة' => out.push('ه'),
            '\u{064B}'..='\u{0670}' | '\u{0640}' => {}
            c if c.is_ascii() => out.push(c.to_ascii_lowercase()),
            c => {
                cased |= !matches!(c, '\u{0600}'..='\u{06FF}' | '\u{0750}'..='\u{077F}' | '\u{2000}'..='\u{206F}'
                    | '\u{FB50}'..='\u{FDFF}' | '\u{FE70}'..='\u{FEFF}');
                out.push(c);
            }
        }
    }
    // JavaScript's toLowerCase, the whole text at once (a final sigma lowers to ς, as there); the Arabic texts, all
    // but a few, need none (lowering them char by char took 13 ms of al-Daraqutni's 5,184 verdicts)
    if cased { out.to_lowercase() } else { out }
}

/// What JavaScript's `\s` matches: its white space and line terminators (U+FEFF too, not U+0085).
fn js_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{000B}' | '\u{000C}' | '\r' | ' ' | '\u{00A0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
    )
}

/// Whether a character is of a word: a letter or a digit, as the window's `\p{L}` and `\p{N}` (the Quranic marks, which
/// Rust counts as alphabetic, are neither).
fn of_a_word(c: char) -> bool {
    c.is_alphanumeric()
        && !matches!(c, '\u{0610}'..='\u{061A}' | '\u{06D6}'..='\u{06DC}' | '\u{06E1}'..='\u{06E4}' | '\u{06E7}' | '\u{06E8}' | '\u{06ED}')
}

/// Whether no letter or digit stands just before `at` in `text`, or just after `end`.
fn free(text: &str, at: usize, end: usize) -> (bool, bool) {
    let before = text[..at].chars().next_back();
    let after = text[end..].chars().next();
    (
        !before.is_some_and(of_a_word),
        !after.is_some_and(of_a_word),
    )
}

/// Where `word` stands whole in `text` from `from` on.
fn whole_word(text: &str, word: &str, from: usize) -> Option<usize> {
    text[from..].match_indices(word).find_map(|(i, _)| {
        let at = from + i;
        (free(text, at, at + word.len()) == (true, true)).then_some(at)
    })
}

/// The article, with the letters joined before it.
const ARTICLES: [&str; 12] = [
    "وبال", "وكال", "وال", "ولل", "فبال", "فكال", "فال", "فلل", "بال", "كال", "لل", "ال",
];
/// The letters joined before a word that has no article.
const JOINED: [char; 5] = ['و', 'ف', 'ب', 'ل', 'ك'];

/// A word as an index may have it instead of as it stands in a text: without the article («الجعظري», in the lexicon
/// «جعظري»), or without a letter joined before it, and without the hamza at its end («قباء», there «قبا»). For what is
/// found nowhere as it was typed, the likeliest first; `true`: only as a whole word, since what is left is short, or a
/// letter taken may be the word's own. Nothing for more words than one. `forms` of `arabic.ts` is the same.
#[must_use]
pub fn forms(typed: &str) -> Vec<(String, bool)> {
    let bare: String = typed
        .trim()
        .chars()
        .filter(|c| !matches!(c, '\u{064B}'..='\u{065F}' | '\u{0670}' | '\u{0640}'))
        .collect();
    if bare.contains(js_space) {
        return Vec::new();
    }
    let article = ARTICLES
        .iter()
        .filter_map(|a| bare.strip_prefix(a))
        .find(|r| r.chars().count() >= 2);
    let joined = bare
        .strip_prefix(JOINED)
        .filter(|r| article.is_none() && r.chars().count() >= 3);
    let without_hamza = [joined, Some(article.unwrap_or(&bare))]
        .into_iter()
        .flatten()
        .filter_map(|f| f.strip_suffix('ء').filter(|f| f.chars().count() >= 3));
    article
        .map(|r| (r.to_owned(), r.chars().count() < 3))
        .into_iter()
        .chain(joined.map(|r| (r.to_owned(), true)))
        .chain(without_hamza.map(|f| (f.to_owned(), true)))
        .collect()
}

/// What is typed into a filter: its folded words (none for an empty or blank filter, which finds everything).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Needle(Vec<String>);

impl Needle {
    /// The folded words of `typed`.
    #[must_use]
    pub fn new(typed: &str) -> Self {
        Self(
            fold(typed)
                .split(js_space)
                .filter(|w| !w.is_empty())
                .map(str::to_owned)
                .collect(),
        )
    }

    /// Whether it has no word: it finds everything.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Whether every word occurs in `folded`, a text already [`fold`]ed.
    #[must_use]
    pub fn finds_folded(&self, folded: &str) -> bool {
        self.0.iter().all(|w| folded.contains(w.as_str()))
    }

    /// [`Self::rank`], or `None` where what was typed does not stand as a whole word.
    #[must_use]
    pub fn rank_whole(&self, folded: &str) -> Option<u8> {
        self.rank(folded).filter(|&r| r <= 2)
    }

    /// How closely a folded text holds what was typed, the closest 0 (`ranker` of `arabic.ts`): the whole text, at its
    /// start, as whole words, inside a word, every word whole in the order typed, every word whole, any other text
    /// with every word; `None` when a word is missing. One letter alone has nothing to rank by: 0.
    #[must_use]
    pub fn rank(&self, folded: &str) -> Option<u8> {
        if !self.finds_folded(folded) {
            return None;
        }
        if let [w] = self.0.as_slice()
            && w.chars().count() == 1
        {
            return Some(0);
        }
        let phrase = self.0.join(" ");
        let as_typed = folded.match_indices(&phrase).map(|(at, _)| {
            let end = at + phrase.len();
            match free(folded, at, end) {
                (true, true) if at > 0 => 2,
                (true, true) if end < folded.len() => 1,
                (true, true) => 0,
                _ => 3,
            }
        });
        if let Some(best) = as_typed.min() {
            return Some(best);
        }
        let mut from = 0;
        let mut ordered = true;
        for w in &self.0 {
            match ordered.then(|| whole_word(folded, w, from)).flatten() {
                Some(at) => from = at + w.len(),
                None if whole_word(folded, w, 0).is_some() => ordered = false,
                None => return Some(6),
            }
        }
        Some(if ordered { 4 } else { 5 })
    }

    /// Whether every word occurs in `text` folded (`has` of `arabic.ts`).
    #[must_use]
    pub fn finds(&self, text: &str) -> bool {
        self.is_empty() || self.finds_folded(&fold(text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folds_as_the_window_does() {
        // harakat, tatweel and the dagger alif dropped; alef, ya and ta marbuta in one form
        assert_eq!(fold("إِبْرَاهِيمُ"), "ابراهيم");
        assert_eq!(fold("آدم أنس ٱلله"), "ادم انس الله");
        assert_eq!(fold("موسى فاطمة"), "موسي فاطمه");
        assert_eq!(fold("هـذا رحمٰن"), "هذا رحمن");
        // the window's range holds the Arabic digits: dropped as it drops them
        assert_eq!(fold("حديث ١٢٣"), "حديث ");
        assert_eq!(fold("Abu ΣΟΦΟΣ"), "abu σοφος");
        assert_eq!(fold("ابن\u{200C}حجر"), "ابن\u{200C}حجر");
    }

    #[test]
    fn a_word_of_a_text_is_also_looked_for_without_what_is_joined_to_it() {
        let of = |f: &str, whole: bool| (f.to_owned(), whole);
        assert_eq!(forms("الجَعْظَرِيُّ"), [of("جعظري", false)]);
        assert_eq!(forms("والجواظ"), [of("جواظ", false)]);
        assert_eq!(forms("للأعقاب"), [of("أعقاب", false)]);
        assert_eq!(forms("الغر"), [of("غر", true)]);
        assert_eq!(forms("فانتدب"), [of("انتدب", true)]);
        assert_eq!(forms("قباء"), [of("قبا", true)]);
        assert_eq!(forms("بالدباء"), [of("دباء", false), of("دبا", true)]);
        assert_eq!(forms("كساء"), [of("ساء", true), of("كسا", true)]);
        // too short, not joined, more than a word
        for none in ["ال", "بئر", "كيت", "جذعة", "ذو السويقتين", ""] {
            assert_eq!(forms(none), [], "{none}");
        }
        assert_eq!(Needle::new("تور").rank_whole("تور"), Some(0));
        assert_eq!(Needle::new("تور").rank_whole("دستور"), None);
    }

    #[test]
    fn what_was_typed_as_it_was_typed_comes_first() {
        let rank = |typed: &str, text: &str| Needle::new(typed).rank(&fold(text));
        assert_eq!(rank("العلم", "العِلْم"), Some(0));
        assert_eq!(rank("العلم", "العلم والعمل"), Some(1));
        assert_eq!(rank("العلم", "كتاب العلم"), Some(2));
        assert_eq!(rank("العلم", "كتاب (العلم)"), Some(2));
        assert_eq!(rank("العلم", "كتاب العلماء"), Some(3));
        assert_eq!(rank("كتاب العلم", "كتاب فضل العلم"), Some(4));
        assert_eq!(rank("العلم كتاب", "كتاب فضل العلم"), Some(5));
        assert_eq!(rank("كتاب العلم", "كتاب فضل العلماء"), Some(6));
        assert_eq!(rank("العلم", "كتاب الصلاة"), None);
        // the best of its places
        assert_eq!(rank("نافع", "ابن نافعة ، نافع"), Some(2));
        // one letter is not ranked
        assert_eq!(rank("ب", "كتاب"), Some(0));
    }

    #[test]
    fn every_word_typed_must_occur() {
        let n = Needle::new("  والصحيح\u{FEFF}حديث المغيره ");
        assert_eq!(
            n,
            Needle(vec!["والصحيح".into(), "حديث".into(), "المغيره".into()])
        );
        assert!(n.finds("والصحيح حديثُ المغيرة بن شعبة"));
        assert!(!n.finds("والصحيح حديث أبي هريرة"));
        // U+0085 is no space for JavaScript's \s: one word
        assert_eq!(Needle::new("a\u{0085}b").0.len(), 1);
        assert!(Needle::new(" \t").is_empty());
        assert!(Needle::new("").finds("anything"));
        assert!(Needle::new("موسي").finds("موسى"));
    }
}
