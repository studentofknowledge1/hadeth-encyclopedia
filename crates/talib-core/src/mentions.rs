//! How a hadith's text names a man its recorded chains do not hold: is he truly mentioned in the matn («أن أبا بكر
//! اشترى بلالا»), or a narrator of another chain the text brings («وقال همام، عن أبي هريرة…» after the hadith), of a
//! follow-up («تابعه شعبة»), or one whose own saying is the report?
//!
//! The tag alone (`<راوي ربط="N">`) does not say it, nor does the place alone (a matn can hold a chain, and a story can
//! go on after the `<متن>` is closed). The words round the name do: a word of transmission that leads to him or from
//! him («عن»، «حدثنا»، «سمعت») makes him a narrator. The rules were written after reading real examples and measured on
//! others; a man named several times is mentioned if one place mentions him.

use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

/// The narrators that stand for a man who is not named or not known («راو لم نهتد إلى تعيينه»، «راو لم نقف له على
/// ترجمة»، «راو موضع إبهام»): no men, so nothing mentions them.
pub const PLACEHOLDERS: std::ops::RangeInclusive<i64> = 0..=2;

/// How a hadith's text names a man who is in none of its recorded chains.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    utoipa::ToSchema,
)]
#[schema(as = MentionKind)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// He is in the story: he speaks, acts, or is spoken of («أن أبا بكر اشترى بلالا»).
    Mentioned,
    /// The rules cannot tell; shown with the mentions, so that none is lost.
    Unclear,
    /// A narrator of a further chain the text brings, after its matn or inside it («وقال همام، عن أبي هريرة…»).
    OtherChain,
    /// A narrator of the hadith's own chain as the text gives it, whom the recorded chain lacks (a book's
    /// transmitters, a compiler's shaykh).
    MainChain,
    /// A narrator of a chain the edition does not print (`<سند_مخفي>`).
    HiddenChain,
    /// Named as one who narrated it too, or for his wording of it («تابعه شعبة»، «وقال شعيب في حديثه»).
    FollowUp,
    /// His own saying is the report («وقال الحسن: تسبى وتكره»، «وقاله قتادة»).
    HisWords,
    /// The compiler or a transmitter of his book speaks («قال أبو علي: بلغني عن أبي عبيد…»).
    Remark,
}

impl Kind {
    /// Whether the man belongs under «ذُكر في المتن».
    #[must_use]
    pub const fn is_mention(self) -> bool {
        matches!(self, Self::Mentioned | Self::Unclear)
    }
}

/// A piece of a text, in its order.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Piece {
    /// A plain word, folded.
    Word(String),
    /// The words the markup gives as a phrase of transmission (`<صيغة_تحديث>`), folded: «حدثنا»، «انه سمع»، but
    /// also «وقال»، «سالت».
    Phrase(Vec<String>),
    /// A person's name.
    Name(Name),
    /// A matn begins.
    Open,
    /// A matn ends.
    Close,
}

/// What the data makes of a named man in the hadith (`نوع` of `<راوي>`), as far as the rules use it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Role {
    /// The compiler, his shaykh or one who transmits his book.
    OfTheBook,
    /// `صاحب_الأثر`: the report is about him or is his.
    Subject,
    /// `رواة_الحديث`: one of the men of a chain.
    InChain,
    #[default]
    Other,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Name {
    /// The narrators it is linked to (none for a man of another index, `<علم_رجل>`).
    narrators: Vec<i64>,
    /// The first word of the name as written, folded: «وشعبة»، «لابي».
    first: String,
    /// What the data makes of him (`نوع`).
    role: Role,
    /// In a chain the edition does not print.
    hidden: bool,
    /// In a statement of the compiler (`<قول نوع="المصنف">`).
    in_statement: bool,
}

/// A character folded for matching, none when it is dropped (vowels, tatweel, marks of direction).
fn fold_char(c: char) -> Option<char> {
    Some(match c {
        '\u{064B}'..='\u{0652}' | '\u{0670}' | '\u{0640}' | '\u{200C}'..='\u{200F}' => return None,
        'أ' | 'إ' | 'آ' => 'ا',
        'ى' => 'ي',
        'ة' => 'ه',
        // not the letters of an entity («&quot;»)
        c if c.is_alphabetic() && !c.is_ascii() => c,
        _ => ' ',
    })
}

/// [`fold_char`] of the letters and vowels of Arabic, U+0600 to U+06FF, which nearly all of a text is: the narrator the
/// most texts name has 1,658 of them read at once.
static ARABIC: LazyLock<[Option<char>; 256]> =
    LazyLock::new(|| std::array::from_fn(|i| char::from_u32(0x600 + i as u32).and_then(fold_char)));

/// The value of an attribute in an element's head, borrowed as it stands.
fn attr<'a>(head: &'a str, name: &str) -> Option<&'a str> {
    let mut rest = head;
    while let Some(at) = rest.find(name) {
        let after = &rest[at + name.len()..];
        // a whole name: «ربط» is not «ربط_التخريج», nor the end of a longer one
        if (at == 0 || rest[..at].ends_with(char::is_whitespace))
            && let Some(value) = after.strip_prefix("=\"")
        {
            return value.split('"').next();
        }
        rest = after;
    }
    None
}

const NAMES: [&str; 6] = [
    "راوي",
    "علم_رجل",
    "علم_نساء",
    "راو_غير_مستخدم",
    "صاحب_أثر_غير_مستخدم",
    "راوي_أعلى_غير_مستخدم",
];
const MATNS: [&str; 5] = [
    "متن",
    "متن_مرفوع_غير_مستخدم",
    "متن_موقوف_غير_مستخدم",
    "متن_مقطوع_غير_مستخدم",
    "متن_معلق",
];
/// What is not the hadith's text: the numbers, the notes of the edition.
const SKIPPED: [&str; 4] = ["رقم_حديث", "رقم_حديث_للعرض", "FootNote", "هامش"];

/// The text of a hadith as pieces.
#[derive(Default)]
struct Reader {
    pieces: Vec<Piece>,
    word: String,
    /// The open phrase of transmission.
    phrase: Option<Vec<String>>,
    /// How many names are open: a name is written inside another when it has two parts in the chain.
    names: usize,
    skipped: usize,
    hidden: usize,
    /// For each open `<قول>`, whether it is the compiler's.
    statements: Vec<bool>,
}

impl Reader {
    fn end_word(&mut self) {
        if self.word.is_empty() {
            return;
        }
        if self.names > 0 {
            if let Some(Piece::Name(n)) = self.pieces.last_mut()
                && n.first.is_empty()
            {
                n.first.clone_from(&self.word);
            }
        } else if let Some(phrase) = &mut self.phrase {
            phrase.push(self.word.clone());
        } else {
            self.pieces.push(Piece::Word(self.word.clone()));
        }
        self.word.clear();
    }

    fn end_phrase(&mut self) {
        if let Some(words) = &mut self.phrase
            && !words.is_empty()
        {
            self.pieces.push(Piece::Phrase(std::mem::take(words)));
        }
    }

    fn text(&mut self, text: &str) {
        if self.skipped > 0 {
            return;
        }
        let arabic = &*ARABIC;
        for c in text.chars() {
            let folded = match c {
                '\u{0600}'..='\u{06FF}' => arabic[c as usize - 0x600],
                c => fold_char(c),
            };
            match folded {
                Some(' ') => self.end_word(),
                Some(c) => self.word.push(c),
                None => {}
            }
        }
    }

    fn open(&mut self, tag: &str, head: &str, closed: bool) {
        if SKIPPED.contains(&tag) {
            self.skipped += usize::from(!closed);
        } else if NAMES.contains(&tag) {
            self.end_word();
            self.end_phrase();
            let narrator = (tag == "راوي")
                .then(|| attr(head, "ربط"))
                .flatten()
                .and_then(|v| v.trim().parse().ok());
            let role = match attr(head, "نوع") {
                Some("المصنف" | "شيخ_المصنف" | "تلميذ_المصنف") => {
                    Role::OfTheBook
                }
                Some("صاحب_الأثر") => Role::Subject,
                Some("رواة_الحديث") => Role::InChain,
                _ => Role::Other,
            };
            if self.names > 0
                && let Some(Piece::Name(outer)) = self.pieces.last_mut()
            {
                outer.narrators.extend(narrator);
            } else {
                self.pieces.push(Piece::Name(Name {
                    narrators: narrator.into_iter().collect(),
                    first: String::new(),
                    role,
                    hidden: self.hidden > 0,
                    in_statement: self.statements.contains(&true),
                }));
            }
            self.names += usize::from(!closed);
        } else if closed {
            self.end_word();
        } else if tag == "صيغة_تحديث" {
            self.end_word();
            self.phrase = Some(Vec::new());
        } else if tag == "سند_مخفي" {
            self.end_word();
            self.hidden += 1;
        } else if tag == "قول" {
            self.end_word();
            self.statements.push(attr(head, "نوع") == Some("المصنف"));
        } else if MATNS.contains(&tag) {
            self.end_word();
            self.end_phrase();
            self.pieces.push(Piece::Open);
        }
    }

    fn close(&mut self, tag: &str) {
        self.end_word();
        if SKIPPED.contains(&tag) {
            self.skipped = self.skipped.saturating_sub(1);
        } else if NAMES.contains(&tag) {
            self.names = self.names.saturating_sub(1);
        } else if tag == "صيغة_تحديث" {
            self.end_phrase();
            self.phrase = None;
        } else if tag == "سند_مخفي" {
            self.hidden = self.hidden.saturating_sub(1);
        } else if tag == "قول" {
            self.statements.pop();
        } else if MATNS.contains(&tag) {
            self.end_phrase();
            self.pieces.push(Piece::Close);
        }
    }

    fn read(mut self, markup: &str) -> Vec<Piece> {
        let mut rest = markup;
        while let Some(at) = rest.find('<') {
            self.text(&rest[..at]);
            let Some(end) = rest[at..].find('>') else {
                break;
            };
            let inner = &rest[at + 1..at + end];
            rest = &rest[at + end + 1..];
            if let Some(tag) = inner.strip_prefix('/') {
                self.close(tag.trim());
            } else {
                let closed = inner.ends_with('/');
                let inner = inner.trim_end_matches('/');
                let (tag, head) = inner.split_once(char::is_whitespace).unwrap_or((inner, ""));
                self.open(tag, head, closed);
            }
        }
        self.text(rest);
        self.end_word();
        self.pieces
    }
}

/// What the words next to a name say of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Sense {
    /// A word of transmission: «عن»، «حدثنا»، «قرات علي».
    Transmits,
    /// «سمعت».
    Hears,
    /// «رواه»، «تابعه»، «في حديث»، «لفظ».
    FollowsUp,
    /// «وقاله».
    SaidIt,
    /// «قال».
    Says,
    /// «ان».
    That,
    /// «يحدث فلانا»: he is told it.
    Told,
    /// «كان».
    Was,
    /// Something else: an act, a word of the story.
    Other,
    /// Nothing before it.
    Nothing,
}

/// A word without a joined «و» or «ف».
fn bare(word: &str) -> &str {
    match word {
        "وجاده" | "وجدت" | "وجد" | "فيه" | "فيها" => word,
        _ => word
            .strip_prefix(['و', 'ف'])
            .filter(|r| r.chars().count() > 1)
            .unwrap_or(word),
    }
}

/// Words that lead from one narrator to the next.
fn transmits(word: &str) -> bool {
    matches!(
        bare(word),
        "عن" | "ثنا"
            | "ثناه"
            | "ثني"
            | "قثنا"
            | "نا"
            | "ناه"
            | "ابنا"
            | "انبا"
            | "انباه"
            | "نبانا"
            | "نباني"
            | "ثبتنيه"
            | "ثبتني"
    ) || [
        "حدثن",
        "حدثه",
        "حدثكم",
        "حدثاه",
        "حدثاني",
        "حدثاناه",
        "حدثته",
        "حدثتها",
        "حدثتن",
        "حدثوه",
        "حدثون",
        "اخبرن",
        "اخبره",
        "اخبركم",
        "اخبراه",
        "اخبراني",
        "اخبرانا",
        "اخبرته",
        "اخبرتن",
        "اخبروه",
        "اخبرون",
        "انبان",
        "انباه",
        "انباكم",
        "انباته",
        "نبئت",
        "لحدثن",
        "لحدثه",
        "خبرن",
    ]
    .iter()
    .any(|s| bare(word).starts_with(s))
        && !matches!(bare(word), "حدثناهم" | "اخبرناه" | "اخبرناهم")
}

fn sense(words: &[&str], phrase: bool) -> Sense {
    // «عن ابيه عمر»، «اخبرنا الشيخ الامام»
    let titles = words.iter().rev().take_while(|w| is_title(w)).count();
    let words = &words[..words.len() - titles];
    let Some(&last) = words.last() else {
        return Sense::Nothing;
    };
    let last = bare(last);
    // «فحدثت به فلانا»، «فذكرت ذلك له»: he is told it, he does not tell it
    if words
        .iter()
        .any(|w| matches!(bare(w), "حدثت" | "ذكرت" | "ذكرته" | "اخبرت" | "بلغ"))
        && last != "عن"
        && last != "ان"
    {
        return Sense::Told;
    }
    if words.iter().any(|w| {
        matches!(
            bare(w),
            "اخبرته" | "حدثته" | "سالت" | "سال" | "سئل" | "سالنا" | "سالته"
        )
    }) && last != "عن"
        && !(phrase && words.len() == 1 && matches!(last, "اخبرته" | "حدثته"))
    {
        return Sense::Other;
    }
    if transmits(last) || (last == "انا" && phrase) {
        return Sense::Transmits;
    }
    if last == "علي"
        && words.iter().any(|w| {
            matches!(
                bare(w),
                "قرات" | "قرانا" | "قرئ" | "قراته" | "قرا" | "املي" | "امله"
            )
        })
    {
        return Sense::Transmits;
    }
    if matches!(
        last,
        "به" | "بهذا" | "هذا" | "لنا" | "لي" | "الحديث" | "الخبر" | "بذلك" | "فيه"
    ) && words.iter().any(|w| transmits(w))
    {
        return Sense::Transmits;
    }
    if words.iter().any(|w| bare(w) == "قال") && matches!(last, "ذلك" | "مثل") {
        return Sense::SaidIt;
    }
    let hears = |w: &str| {
        matches!(
            w,
            "سمعت"
                | "سمع"
                | "سمعا"
                | "سمعنا"
                | "سمعه"
                | "سمعته"
                | "اسمع"
                | "سمعوا"
                | "اسمعته"
                | "لسمعت"
                | "سمعني"
        )
    };
    // «بقراءه فلان»، «سمعته من فلان»، «اشهد علي فلان انه حدثني»
    if last == "بقراءه"
        || (last == "من" && words.iter().rev().take(3).any(|w| hears(bare(w))))
        || (last == "علي" && words.iter().any(|w| bare(w) == "اشهد"))
    {
        return Sense::Transmits;
    }
    if hears(last) {
        return Sense::Hears;
    }
    match last {
        "رواه" | "روي" | "يروي" | "يرويه" | "رواها" | "رويه" | "رواية" | "روايه" | "تابعه"
        | "تابعهما" | "تابعهم" | "رفعه" | "وصله" | "ارسله" | "وقفه" | "اسنده" | "ذكره" | "حكاه"
        | "زاد" | "لفظ" | "خبر" | "حديث" | "حديثه" | "وافقه" | "خالفه" | "خالفهم" | "خالفهما"
        | "تفرد" | "زادني" | "زادنا" | "شك" | "حدث" | "اسناده" | "جوده" | "قصر" | "اختصره" => {
            Sense::FollowsUp
        }
        "قاله" | "قالها" | "قالاه" | "كذلك" => Sense::SaidIt,
        "قال" if words.len() > 1 && words[words.len() - 2] == "وكذلك" => Sense::SaidIt,
        "قال" | "قالت" | "قالا" | "يقول" | "زعم" | "ذكر" | "قول" | "عند" => {
            Sense::Says
        }
        "لي" | "لنا" | "له"
            if words
                .iter()
                .any(|w| matches!(bare(w), "قال" | "قالت" | "ذكر")) =>
        {
            Sense::Says
        }
        "عنه"
            if words.iter().any(|w| {
                bare(w) == "ذكره" || bare(w).starts_with("حكا") || bare(w).starts_with("روا")
            }) =>
        {
            Sense::FollowsUp
        }
        "فيه" if words.iter().any(|w| bare(w).starts_with("زاد")) => Sense::FollowsUp,
        "به" if words.iter().any(|w| matches!(bare(w), "تفرد" | "انفرد")) => {
            Sense::FollowsUp
        }
        "يذكر" if words.contains(&"لم") => Sense::FollowsUp,
        "ان" | "انه" => Sense::That,
        // «كان يحدث فلان»: there he tells it
        "يحدث" | "يحدثان" | "يحدثون" => {
            if words.iter().any(|w| bare(w) == "كان") {
                Sense::Says
            } else {
                Sense::Told
            }
        }
        "كان" | "كانت" => Sense::Was,
        _ => Sense::Other,
    }
}

/// A kinship or a title between the words of transmission and the name.
fn is_title(word: &str) -> bool {
    matches!(
        word,
        "ابيه"
            | "ابي"
            | "ابيها"
            | "اباه"
            | "اباها"
            | "جده"
            | "جدي"
            | "جدته"
            | "عمه"
            | "عمي"
            | "عمته"
            | "اخيه"
            | "اخي"
            | "اختي"
            | "اخته"
            | "عمتي"
            | "خالي"
            | "خالتي"
            | "امي"
            | "امه"
            | "خاله"
            | "خالته"
            | "والدي"
            | "الشيخ"
            | "الشيخان"
            | "الشيوخ"
            | "المشايخ"
            | "الامام"
            | "الحافظ"
            | "القاضي"
            | "الفقيه"
            | "الامير"
            | "السيد"
            | "الشريف"
            | "الاستاذ"
            | "مولاه"
            | "مولاي"
            | "الجليل"
            | "الاصيل"
            | "ابو"
            | "الامامان"
    )
}

/// The blessings and small words between a name and what is said of it.
fn is_blessing(word: &str) -> bool {
    matches!(
        word,
        "رضي"
            | "الله"
            | "عنه"
            | "عنها"
            | "عنهما"
            | "عنهم"
            | "رحمه"
            | "رحمهما"
            | "رحمها"
            | "تعالي"
            | "ايضا"
            | "عليه"
            | "السلام"
            | "وارضاه"
            | "وسلم"
            | "واله"
    )
}

/// The pieces of one text and where its matns are.
struct Text {
    pieces: Vec<Piece>,
}

impl Text {
    fn name(&self, i: usize) -> Option<&Name> {
        match self.pieces.get(i) {
            Some(Piece::Name(n)) => Some(n),
            _ => None,
        }
    }

    /// The first name of the row «فلان وفلان وفلان» the name `i` is in.
    fn head(&self, mut i: usize) -> usize {
        loop {
            // «حدثنا منصور، او حميد»
            if i > 1
                && self.pieces[i - 1] == Piece::Word("او".to_owned())
                && self.name(i - 2).is_some()
            {
                i -= 2;
            } else if i > 0
                && self.name(i).is_some_and(|n| n.first.starts_with('و'))
                && self.name(i - 1).is_some()
            {
                i -= 1;
            } else {
                return i;
            }
        }
    }

    /// The last name of that row.
    fn tail(&self, mut i: usize) -> usize {
        while self.name(i + 1).is_some_and(|n| n.first.starts_with('و')) {
            i += 1;
        }
        i
    }

    /// The words right before a piece, back to a name or the edge of a matn: at most four, or one phrase.
    fn before(&self, i: usize) -> (Vec<&str>, bool) {
        if i > 0
            && let Piece::Phrase(p) = &self.pieces[i - 1]
        {
            return (p.iter().map(String::as_str).collect(), true);
        }
        let mut words: Vec<&str> = Vec::new();
        for piece in self.pieces[..i].iter().rev() {
            match piece {
                Piece::Word(w) if words.len() < 5 => words.push(w),
                // «فحدثت بهذا الحديث فلانا»
                Piece::Phrase(p) if words.len() < 4 => {
                    words.extend(p.iter().rev().map(String::as_str));
                    break;
                }
                _ => break,
            }
        }
        words.reverse();
        (words, false)
    }

    /// The words after a piece, up to `n`, over the blessings and into phrases, up to a name or the edge of a matn; and
    /// that stop.
    fn after(&self, i: usize, n: usize) -> (Vec<(&str, bool)>, Option<&Piece>) {
        let mut words = Vec::new();
        for (at, piece) in self.pieces.iter().enumerate().skip(i + 1) {
            match piece {
                // «صلي الله عليه وسلم», not «صلي ركعتين»
                Piece::Word(w)
                    if w == "صلي"
                        && matches!(self.pieces.get(at + 1), Some(Piece::Word(n)) if n == "الله") =>
                    {}
                Piece::Word(w) if is_blessing(w) => {}
                Piece::Word(w) => words.push((w.as_str(), false)),
                Piece::Phrase(p) => words.extend(p.iter().map(|w| (w.as_str(), true))),
                stop => return (words, Some(stop)),
            }
            if words.len() >= n {
                break;
            }
        }
        (words, None)
    }

    /// Whether he goes on to narrate from another: «…: حدثنا فلان»، «…، عن أبيه».
    fn narrates_on(&self, i: usize, inside: bool) -> bool {
        let (words, stop) = self.after(self.tail(i), 7);
        let mut at = 0;
        while let Some(&(w, _)) = words.get(at) {
            if !matches!(
                bare(w),
                "قال"
                    | "قالت"
                    | "قالا"
                    | "يقول"
                    | "انه"
                    | "انها"
                    | "انهما"
                    | "يحدث"
                    | "ذكر"
                    | "ان"
                    | "كان"
                    | "قالوا"
                    | "هكذا"
                    | "اشهد"
            ) {
                break;
            }
            at += 1;
        }
        let Some(&(w, phrase)) = words.get(at) else {
            return false;
        };
        if inside && !phrase {
            return false;
        }
        let word = bare(w);
        let leads = transmits(word)
            || (word == "انا" && phrase)
            || matches!(
                word,
                "سمع" | "سمعت" | "سمعا" | "سمعه" | "سمعته" | "بلغني" | "سمعنا" | "سمعناه"
            );
        if !leads {
            return false;
        }
        if inside {
            // in a story: only when he names whom he has it from
            let next = words.get(at + 1).map(|(w, _)| *w);
            return match next {
                None => matches!(stop, Some(Piece::Name(_))),
                Some(w) => matches!(
                    w,
                    "ابيه" | "ابي" | "جده" | "امه" | "عمه" | "رجل" | "اخي" | "اخيه"
                ),
            };
        }
        true
    }

    /// Whether he hands on what another told him: «زعم حميد ان بكرا حدثه»، «ان فلانا كان يقول: قال النبي».
    fn reports(&self, i: usize, lead: Sense) -> bool {
        let (words, stop) = self.after(self.tail(i), 6);
        let words: Vec<&str> = words.iter().map(|(w, _)| bare(w)).collect();
        if words == ["ان"] && matches!(stop, Some(Piece::Name(_))) {
            let at = self.tail(i) + 2;
            return self.pieces[at..]
                .iter()
                .position(|p| matches!(p, Piece::Name(_)))
                .is_some_and(|n| {
                    let (after, _) = self.after(self.tail(at + n), 3);
                    after
                        .iter()
                        .any(|(w, _)| ["حدثه", "اخبره"].iter().any(|s| bare(w).starts_with(s)))
                });
        }
        let said = words
            .iter()
            .skip_while(|w| matches!(**w, "كان" | "كانا"))
            .copied()
            .collect::<Vec<_>>();
        lead == Sense::That
            && matches!(
                said[..],
                [
                    "يقول" | "يقولان" | "قال" | "قالا",
                    "قال" | "سمعت" | "سمعنا",
                    "رسول" | "النبي",
                    ..
                ]
            )
    }

    /// Whether the name at piece `i` begins with a joined «و», not with a و of its own («وكيع»).
    fn is_joined(&self, i: usize) -> bool {
        self.name(i).is_some_and(|n| {
            n.first.starts_with('و')
                && ![
                    "وكيع",
                    "وهب",
                    "وهيب",
                    "واثله",
                    "وائل",
                    "ورقاء",
                    "وابصه",
                    "واسع",
                    "وبره",
                    "وحشي",
                    "والان",
                    "وراد",
                    "واصل",
                    "واقد",
                    "والد",
                    "واهب",
                ]
                .contains(&n.first.as_str())
        })
    }

    /// Whether the matn right after the name at piece `i` begins by calling someone («يا كعب»).
    fn addresses(&self, i: usize) -> bool {
        self.pieces[i + 1..]
            .iter()
            .find(|p| **p != Piece::Open)
            .is_some_and(|p| *p == Piece::Word("يا".to_owned()))
    }

    /// Whether the matn that opens with «قال فلان:», the name at piece `i`, is that saying and nothing else: no other
    /// person is in it.
    fn is_whole_matn(&self, i: usize) -> bool {
        i > 1
            && matches!(self.pieces[i - 1], Piece::Phrase(_) | Piece::Word(_))
            && (self.pieces[i - 2] == Piece::Open
                || (i > 2
                    && self.pieces[i - 3] == Piece::Open
                    && matches!(&self.pieces[i - 1], Piece::Word(w) if matches!(w.as_str(), "لي" | "لنا"))))
            && self.pieces[i + 1..]
                .iter()
                .take_while(|p| **p != Piece::Close)
                .all(|p| !matches!(p, Piece::Name(_)))
    }

    /// «وقال فلان», the start of a remark on what was told before.
    fn remarks(&self, i: usize) -> bool {
        self.before(self.head(i)).0.last() == Some(&"وقال")
    }

    /// How the text names the man at piece `i`; `inside` a matn, or `before_matn`, before the first one.
    fn place(&self, i: usize, inside: bool, before_matn: bool) -> Kind {
        let Some(name) = self.name(i) else {
            return Kind::Unclear;
        };
        if name.hidden {
            return Kind::HiddenChain;
        }
        let chain = if before_matn {
            Kind::MainChain
        } else {
            Kind::OtherChain
        };
        let head = self.head(i);
        let (words, phrase) = self.before(head);
        let lead = sense(&words, phrase);
        let last = words.last().map_or("", |w| bare(w));
        let narrates_on = self.narrates_on(i, inside);
        if name.role == Role::OfTheBook {
            return if matches!(lead, Sense::Transmits | Sense::Hears) || narrates_on || before_matn
            {
                chain
            } else {
                Kind::Remark
            };
        }
        let (next, stop) = self.after(self.tail(i), 6);
        let first = next.first().map(|(w, _)| bare(w));
        // «سمعه فلان من فلان»
        let narrates_on =
            narrates_on || (lead == Sense::Hears && first == Some("من")) || self.reports(i, lead);
        // «وقال الزهري مثله»
        let the_same = matches!(lead, Sense::Says | Sense::Transmits)
            && matches!(
                first,
                Some("مثله" | "مثل" | "نحوه" | "نحو" | "ذلك" | "كذلك" | "بمثله")
            )
            && (next.len() <= 4 || (lead == Sense::Says && first != Some("ذلك")));
        // «واما الثوري فذكره عن عاصم»
        if last == "اما" && matches!(first, Some("ذكره" | "رواه" | "ذكر" | "قال"))
        {
            return Kind::FollowUp;
        }
        let around = Around {
            name,
            at: i,
            head,
            lead,
            last,
            chain,
            first,
            narrates_on,
            the_same,
            // «سمعت فلانا يقوله»
            says_it: next
                .iter()
                .take(3)
                .any(|(w, _)| matches!(bare(w), "يقوله" | "قاله" | "يقولها"))
                || (lead == Sense::Hears
                    && matches!(next[..], [("يقول", _), ("ذلك" | "مثل" | "مثله", _), ..])),
            speaks_soon: next.iter().take(3).any(|(w, _)| speaks(bare(w))),
            of_his_hadith: next
                .iter()
                .take(3)
                .any(|(w, _)| matches!(*w, "حديثه" | "روايته" | "حديثهما")),
            words,
            phrase,
            next,
            stop,
        };
        if !inside && self.hands_it_on(&around) {
            return chain;
        }
        if self.is_spoken_to(&around) {
            return Kind::Mentioned;
        }
        if inside {
            self.place_inside(&around)
        } else {
            self.place_outside(&around)
        }
    }

    /// «فحدثت به النعمان، فقال: حدثني ابو سعيد»: told the hadith, he has it from another himself.
    fn hands_it_on(&self, a: &Around) -> bool {
        a.lead == Sense::Told
            && a.last != "يحدث"
            && ((a.narrates_on && a.first == Some("قال"))
                || (!matches!(a.first, Some("عن" | "قلت"))
                    && self.after(self.tail(a.at), 9).0.iter().any(|&(w, p)| {
                        p && (transmits(w) && !w.ends_with("ته")
                            || matches!(bare(w), "حدث" | "سمعت" | "سمعته" | "لسمعت"))
                    }))
                || (matches!(a.next[..], [("فقال", _), ("قال", true)])
                    && matches!(a.stop, Some(Piece::Name(_)))))
    }

    /// Whether another speaks to him or tells him something, or he only hears it.
    fn is_spoken_to(&self, a: &Around) -> bool {
        // «قال لفلان»، «قلت لفلان»
        let object = self.name(a.head).is_some_and(|n| {
            n.first.starts_with('ل')
                && !["ليث", "لقمان", "لقيط", "لاحق", "لبيد", "لبابه"].contains(&n.first.as_str())
        });
        // «فحدثته محمدا»، «قيس حدث الوليد»
        let told_to = a.head > 1
            && match a.last {
                "حدثته" | "اخبرته" => {
                    a.name.first.chars().count() > 3 && a.name.first.ends_with('ا')
                }
                "حدث" | "اخبر" => self.name(a.head - 2).is_some(),
                _ => false,
            };
        // «فسمع الاشعث ابن مسعود يذكره»
        let hearer = a.lead == Sense::Hears
            && a.next.is_empty()
            && matches!(a.stop, Some(Piece::Name(_)))
            && a.last == "سمع";
        // «قال عمر: يا كعب، حدثنا عن الموت»
        let calls = a.lead == Sense::Says
            && a.stop == Some(&Piece::Open)
            && a.next.is_empty()
            && self.addresses(self.tail(a.at));
        a.lead == Sense::Told
            || told_to
            || (object && a.lead != Sense::Transmits)
            || hearer
            // «… وانس شاهد»
            || matches!(a.first, Some("شاهد" | "جالس" | "حاضر" | "عنده"))
            || calls
    }

    /// The lead of the name before `head`, when a word or a phrase stands between the two.
    fn lead_before(&self, head: usize) -> Option<Sense> {
        self.name(head.checked_sub(2)?)?;
        let (words, phrase) = self.before(self.head(head - 2));
        Some(sense(&words, phrase))
    }

    /// A name inside a matn.
    fn place_inside(&self, a: &Around) -> Kind {
        // «فقال ايوب، عن ابن سيرين»
        let from_a_teller = a.words == ["عن"] && self.lead_before(a.head) == Some(Sense::Says);
        let told = from_a_teller
            || (a.lead == Sense::Transmits
                && (a.phrase || !a.last.is_empty() && !a.last.ends_with("عن")));
        // «فقال ابن عباس، حدثني اسامه»: his answer in the story; «لا يقضي به حتي حدثه الاسود»
        let acts = a.words.last() == Some(&"فقال")
            || (a.lead == Sense::Transmits
                && a.phrase
                && a.head > 1
                && self.pieces[a.head - 2] == Piece::Word("حتي".to_owned()));
        // «واخبرني من سمع جابرا يقول»
        let heard_by_a_teller = a.lead == Sense::Hears
            && a.speaks_soon
            && self.lead_before(a.head) == Some(Sense::Transmits);
        // «قال عطاء: لا باس به، وعمرو بن دينار»: he says it too
        let says_it_too = a.head == a.at
            && a.name.first != "وابي"
            && self.is_joined(a.at)
            && a.at > 0
            && matches!(self.pieces[a.at - 1], Piece::Word(_))
            && !matches!(
                a.words.last(),
                Some(&("وسلم" | "واله" | "انا" | "هو" | "هي" | "نحن"))
            )
            && ((a.next.is_empty() && matches!(a.stop, Some(Piece::Close)))
                || matches!(a.first, Some("قلت" | "قالا")));
        // «… ان عائشه حدثتها»
        let tells_another = a.lead == Sense::That
            && a.next.first().is_some_and(|&(w, p)| {
                p && transmits(w) && w.ends_with(['ه', 'ا', 'م']) && !w.ends_with("نا")
            });
        // «فحسبت ان ابن المسيب قال»
        let supposed = a.lead == Sense::That && a.words.iter().any(|w| bare(w) == "حسبت");
        // «⟪سمعت فلانا يقول …»: the matn opens with a chain
        let opens_with_a_chain = a.lead == Sense::Hears
            && a.phrase
            && a.speaks_soon
            && !a.speaks_to()
            && a.name.role != Role::Subject
            && self.pieces[..a.head]
                .iter()
                .rev()
                .take(2)
                .any(|p| *p == Piece::Open);
        // «ان فلانا كان يحدث»
        let used_to_tell = a.lead == Sense::That
            && a.next
                .iter()
                .find(|(w, _)| bare(w) != "كان")
                .is_some_and(|&(w, p)| bare(w) == "يحدث" && p);
        if acts {
            Kind::Mentioned
        } else if (told && a.the_same) || says_it_too {
            Kind::HisWords
        } else if told
            || a.narrates_on
            || tells_another
            || heard_by_a_teller
            || supposed
            || opens_with_a_chain
        {
            a.chain
        } else if a.of_his_hadith
            || (a.lead == Sense::FollowsUp && a.words.ends_with(&["في", "حديث"]))
        {
            Kind::FollowUp
        } else if a.lead == Sense::SaidIt
            || a.the_same
            || (a.says_it
                && matches!(
                    a.lead,
                    Sense::Was | Sense::That | Sense::Says | Sense::Hears
                ))
            || (a.lead == Sense::Says && self.is_whole_matn(a.head))
        {
            Kind::HisWords
        } else if used_to_tell {
            a.chain
        } else {
            Kind::Mentioned
        }
    }

    /// A name outside the matns: in a chain, in a remark, or in a story told round the matn.
    fn place_outside(&self, a: &Around) -> Kind {
        // «واكبر ظني انه ابو سعيد»: who a man of the chain is
        if a.words.iter().any(|w| matches!(*w, "ظني" | "وحسبت")) {
            return a.chain;
        }
        let opens_a_matn = a.stop == Some(&Piece::Open);
        match a.lead {
            Sense::Transmits if a.the_same => Kind::HisWords,
            Sense::Transmits => a.chain,
            // «سمعت فلانا يقول للقاسم»، «سمعت فلانا ⟪يسال عطاء»
            Sense::Hears if a.speaks_to() || self.asks(a.at) => Kind::Mentioned,
            Sense::Hears => {
                if a.speaks_soon
                    || a.narrates_on
                    || a.says_it
                    || matches!(
                        a.first,
                        None | Some(
                            "في" | "ان" | "هو" | "غير" | "نحوه" | "مثله" | "بمثله" | "بهذا"
                        )
                    )
                {
                    a.chain
                } else {
                    Kind::Mentioned
                }
            }
            Sense::FollowsUp => Kind::FollowUp,
            // «ذكر ذلك شباك لابراهيم»
            Sense::SaidIt
                if a.next.is_empty()
                    && matches!(a.stop, Some(Piece::Name(n)) if n.first.starts_with('ل')) =>
            {
                Kind::Mentioned
            }
            Sense::SaidIt => Kind::HisWords,
            // «دخل علي معاويه فاخبره بهذا»
            Sense::Other
                if a.next.first().is_some_and(|(w, _)| {
                    matches!(*w, "فاخبره" | "فحدثه" | "فاخبرته" | "فحدثته")
                }) =>
            {
                Kind::Mentioned
            }
            Sense::Other if !a.narrates_on || !a.phrase => {
                let asked = a
                    .words
                    .iter()
                    .any(|w| matches!(bare(w), "حدثت" | "ذكرت" | "سالت"));
                if a.name.in_statement {
                    Kind::FollowUp
                } else if a.narrates_on && !asked {
                    a.chain
                } else {
                    Kind::Mentioned
                }
            }
            _ if a.narrates_on => a.chain,
            // «وذكر ابا هريره فقال: كان من اكثر اصحابه روايه»
            Sense::Says if a.name.first == "ابا" && a.last == "ذكر" => Kind::Mentioned,
            Sense::Says => {
                if a.of_his_hadith || a.name.in_statement {
                    Kind::FollowUp
                } else if a.name.role != Role::InChain
                    && matches!(a.words.last(), Some(&("فقال" | "فقالت")))
                    // «قال قتاده: فقال الحسن: …» is another's report
                    && (!opens_a_matn
                        || (a.name.role == Role::Subject
                            && a.head > 1
                            && self.name(a.head - 2).is_none()))
                {
                    // a story that goes on after its matn: «فقال كعب: ذلك يوم في كل سنه؟»
                    Kind::Mentioned
                } else {
                    Kind::HisWords
                }
            }
            // «كان كثير يحدث ان ابن عباس كان يحدث»، «بلغني ان ربيعه يسنده»
            Sense::That
                if a.next.iter().take(2).any(|&(w, p)| {
                    bare(w) == "يحدث"
                        || (p && bare(w).starts_with("يحدث"))
                        || (p && matches!(w, "حدثت" | "حدث"))
                        || matches!(w, "يسنده" | "يسند" | "يرويه")
                }) =>
            {
                a.chain
            }
            Sense::That if a.says_it || (a.speaks_soon && a.next.len() <= 2 && opens_a_matn) => {
                Kind::HisWords
            }
            Sense::Was if a.first.is_some_and(speaks) || (a.speaks_soon && opens_a_matn) => {
                Kind::HisWords
            }
            Sense::That | Sense::Was | Sense::Other | Sense::Told => Kind::Mentioned,
            // «ثنا ابو حمزه عمران بن عطاء», one man under two names
            Sense::Nothing if a.head > 0 && self.name(a.head - 1).is_some() => {
                let (words, phrase) = self.before(self.head(a.head - 1));
                match sense(&words, phrase) {
                    Sense::Transmits => a.chain,
                    Sense::Nothing => Kind::Unclear,
                    _ => Kind::Mentioned,
                }
            }
            // «قاله عطاء: … وعمرو»
            Sense::Nothing
                if (opens_a_matn && a.next.is_empty())
                    || (a.head > 0 && a.name.first.starts_with('و')) =>
            {
                Kind::HisWords
            }
            Sense::Nothing => Kind::Unclear,
        }
    }

    /// «سمعت فلانا ⟪يسال عطاء»: the matn after the name at piece `i` begins with his question.
    fn asks(&self, i: usize) -> bool {
        let next = self.tail(i) + 1;
        self.pieces.get(next) == Some(&Piece::Open)
            && matches!(self.after(next, 1).0.first(), Some((w, _)) if bare(w) == "يسال")
    }
}

/// What stands round a name.
struct Around<'a> {
    name: &'a Name,
    /// Its piece.
    at: usize,
    /// The first name of its row («فلان وفلان»).
    head: usize,
    /// The words before the row, and whether they are one phrase of the markup.
    words: Vec<&'a str>,
    phrase: bool,
    /// What they say of it, and the last of them (bare, empty when there is none).
    lead: Sense,
    last: &'a str,
    /// The words after the row, whether each is of a phrase, and the name or edge of a matn they stop at.
    next: Vec<(&'a str, bool)>,
    stop: Option<&'a Piece>,
    /// The first of them, bare.
    first: Option<&'a str>,
    /// The kind he is of when he is a narrator here.
    chain: Kind,
    narrates_on: bool,
    /// «مثله»، «نحو ذلك».
    the_same: bool,
    /// «يقوله».
    says_it: bool,
    /// «يقول» is one of the next three words.
    speaks_soon: bool,
    /// «في حديثه».
    of_his_hadith: bool,
}

impl Around<'_> {
    /// «يقول للقاسم».
    fn speaks_to(&self) -> bool {
        self.first.is_some_and(speaks)
            && matches!(self.stop, Some(Piece::Name(n)) if n.first.starts_with('ل'))
    }
}

/// A word that begins what a man says or hands on.
fn speaks(word: &str) -> bool {
    matches!(
        word,
        "قال"
            | "قالت"
            | "يقول"
            | "تقول"
            | "يحدث"
            | "قالا"
            | "قالوا"
            | "يقولان"
            | "يذكر"
            | "ذكر"
            | "يرفعه"
            | "يخبر"
            | "يحدثنا"
            | "ينميه"
            | "يبلغ"
            | "يزعم"
            | "يزعمون"
    )
}

/// How the text of a hadith (`markup`) names a narrator who is in none of its recorded chains; none when it does not
/// name him.
#[must_use]
pub fn kind_of(markup: &str, narrator: i64) -> Option<Kind> {
    let text = Text {
        pieces: Reader::default().read(markup),
    };
    let (mut depth, mut matns, mut found) = (0_usize, 0_usize, None);
    for (i, piece) in text.pieces.iter().enumerate() {
        match piece {
            Piece::Open => {
                depth += 1;
                matns += 1;
            }
            Piece::Close => depth = depth.saturating_sub(1),
            Piece::Name(n) if n.narrators.contains(&narrator) => {
                let mut kind = text.place(i, depth > 0, matns == 0);
                // «… عن سفيان … وقال سفيان: البخس الحرام»: a man of the chain explains the matn
                if kind == Kind::Mentioned
                    && depth > 0
                    && found == Some(Kind::MainChain)
                    && text.remarks(i)
                {
                    kind = Kind::Remark;
                }
                if kind == Kind::Mentioned {
                    return Some(kind);
                }
                found = Some(found.map_or(kind, |f: Kind| f.min(kind)));
            }
            _ => {}
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The markup of a sentence written shortly: `{name}` a narrator of the hadith, `{*name}` the man asked for (7),
    /// `{!name}` him as the one the report is of, `⟪…⟫` a matn, `‹…›` a phrase of transmission.
    fn kind(text: &str) -> Option<Kind> {
        let mut markup = String::new();
        let mut rest = text.chars().peekable();
        while let Some(c) = rest.next() {
            match c {
                '{' => markup.push_str(match rest.peek() {
                    Some('*') => {
                        rest.next();
                        "<راوي اسم=\"-\" ربط=\"7\" نوع=\"شاهد\">"
                    }
                    Some('!') => {
                        rest.next();
                        "<راوي اسم=\"-\" ربط=\"7\" نوع=\"صاحب_الأثر\">"
                    }
                    _ => "<راوي ربط=\"5\" نوع=\"رواة_الحديث\">",
                }),
                '}' => markup.push_str("</راوي>"),
                '⟪' => markup.push_str("<متن>"),
                '⟫' => markup.push_str("</متن>"),
                '‹' => markup.push_str("<صيغة_تحديث>"),
                '›' => markup.push_str("</صيغة_تحديث>"),
                c => markup.push(c),
            }
        }
        kind_of(&markup, 7)
    }

    #[track_caller]
    fn all(expected: Kind, texts: &[&str]) {
        for text in texts {
            assert_eq!(kind(text), Some(expected), "{text}");
        }
    }

    #[test]
    fn who_acts_speaks_or_is_told_of_in_the_story_is_mentioned() {
        all(
            Kind::Mentioned,
            &[
                "‹عن›{عطاء}⟪أن {أبا بكر}اشترى{*بلالا}بخمس أواق⟫",
                "‹عن›{علقمة}قال: ⟪أُتي{*عبد الله}في امرأة تزوجها رجل⟫",
                "⟪قال{عمر}: يا{*أبا بكر}، كيف تقاتل الناس؟⟫",
                "⟪فقال{عمر}{*لأبي عبيدة}: ابسط يدك⟫",
                "⟪صليت خلف رسول الله صلى الله عليه وسلم{وأبي بكر}{*وعمر}⟫",
                // an act told of him
                "⟪لا بأس أن يعجل⟫. قال{معمر}: وكان{*الحسن}يكرهه",
                // the story goes on after the matn
                "⟪فيه ساعة لا يوافقها عبد إلا أعطاه⟫، فقال{*كعب}: ذلك يوم في كل سنة؟",
                // told the hadith, he speaks of it
                "⟪أمر بلال أن يشفع الأذان⟫. ‹فحدثت به›{*أيوب}، فقال: إلا الإقامة",
                // his answer in the story, though he has it from another
                "⟪الذهب بالذهب مثلا بمثل، فقال{*ابن عباس}، ‹حدثني›{أسامة}أن ذلك كان نسأ⟫",
            ],
        );
    }

    #[test]
    fn a_man_of_a_second_chain_is_not_mentioned() {
        all(
            Kind::OtherChain,
            &[
                // البخاري 2055
                "‹عن›{أنس}قال: ⟪لولا أن تكون صدقة لأكلتها⟫. ‹وقال›{*همام}، ‹عن›{أبي هريرة}: ⟪أجد تمرة⟫",
                "⟪الدين النصيحة⟫. ‹وحدثنا›{محمد}، ‹عن›{*سفيان}، ‹عن›{سهيل}بمثله",
                // told it, he has it from another himself
                "⟪إن في الجنة لشجرة⟫. قال{أبو حازم}: ‹فحدثت به›{*النعمان}فقال: ‹حدثني›{أبو سعيد}",
                // a chain inside the matn
                "⟪فأخبرني{من}‹سمع›{*جابر بن عبد الله}قال: كنت فيمن رجمه⟫",
                "⟪الخراج بالضمان⟫. ‹فزعم›{حميد}أن{*بكرا}‹حدثه›، ‹عن›{أبي رافع}",
            ],
        );
        // the chain before the matn, one of whose men the recorded chain lacks
        all(
            Kind::MainChain,
            &[
                "‹أخبرنا›{*أبو طاهر}، قال: ‹حدثنا›{أبو بكر}: ⟪إنما الأعمال بالنيات⟫",
                "‹حدثنا›{منصور}، أو{*حميد}، ‹عن›{أنس}: ⟪يسروا⟫",
            ],
        );
    }

    #[test]
    fn a_follow_up_and_a_saying_of_his_own_are_not_mentions() {
        all(
            Kind::FollowUp,
            &[
                "⟪مثل المؤمن مثل السنبلة⟫. تابعه{*شعبة}",
                "⟪المسلم من سلم المسلمون⟫. رواه{*شعبة}‹عن›{قتادة}",
                "⟪لا صلاة⟫. وزادني فيه{*محمد بن أبان}بهذا الإسناد",
            ],
        );
        all(
            Kind::HisWords,
            &[
                "⟪تسبى المرتدة⟫. وقال{*الحسن}: تسبى وتكره",
                "⟪لا يقطع⟫. وقاله{*قتادة}",
                "‹عن›{عطاء}⟪يعتق كله⟫. ‹وقال›{*الزهري}مثله",
                "‹حدثنا›{معمر}: ⟪قال{!الزهري}: لا بأس به⟫",
            ],
        );
    }

    #[test]
    fn a_hidden_chain_and_the_compilers_own_remark_are_told_apart() {
        assert_eq!(
            kind_of(
                "<متن>خيركم خيركم لأهله</متن> <سند_مخفي نص=\"-\"><راوي ربط=\"7\">سفيان</راوي></سند_مخفي>",
                7
            ),
            Some(Kind::HiddenChain)
        );
        assert_eq!(
            kind_of(
                "<متن>أسفروا بالفجر</متن> قال <راوي ربط=\"7\" نوع=\"المصنف\">أبو عيسى</راوي>: وفي الباب",
                7
            ),
            Some(Kind::Remark)
        );
    }

    #[test]
    fn one_mention_is_enough_and_no_name_is_none() {
        // «وقال همام، عن…» and then in the story
        assert_eq!(
            kind("⟪لا نورث⟫. ‹وقال›{*عمر}، ‹عن›{أبي بكر}: ⟪فجاء{*عمر}فجلس⟫"),
            Some(Kind::Mentioned)
        );
        assert_eq!(kind("⟪فجاء{عمر}فجلس⟫"), None);
        assert_eq!(kind_of("", 7), None);
        // a text cut in a tag is read up to it
        assert_eq!(kind_of("<متن>فجاء <راوي ربط=\"7", 7), None);
    }
}
