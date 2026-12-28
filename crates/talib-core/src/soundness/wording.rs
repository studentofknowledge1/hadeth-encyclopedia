//! Whether one hadith's text is another's: how much of its own words (its matn) the other has, in their order.
//!
//! A takhreej group joins texts of one companion, some of them other sayings altogether (مصنف عبد الرزاق 7905 «من فطر
//! صائما» with مسلم 1895 «من جهز غازيا»), so being in one is no proof. What is asked is how much of **this** text the
//! other covers, and never the reverse: a long text that holds one short sentence of مسلم is not مسلم's.
//!
//! The words are those of the `<متن>` elements only: a text without one agrees with nothing (its chain's words would
//! count). Each keeps the kind of its matn, so the Prophet's words never agree with a companion's: «العلم بالتعلم»
//! as a saying of a companion in البخاري is no origin of the hadith.

use std::collections::HashSet;

/// The least share of a text's words that the other must have, in their order.
///
/// Read on pairs of a group with البخاري or مسلم (December 2026): from 0.6 up they were one hadith; between 0.6 and
/// 0.75 one side often adds a sentence of its own, or gives another number.
const COVERED: f64 = 0.75;
/// The same for a takhreej's places, where nothing is built on the answer but the order of the list: from here up they
/// were one hadith («إنما الأعمال بالنية … يتزوجها» of مسلم for «بالنيات … ينكحها»).
const NEAR: f64 = 0.6;
/// The most words in a row a text may have that the other lacks: more is a sentence of its own.
const MOST_ADDED: usize = 5;
/// The most words of the other's own in which a «لا» would change what the two share: a longer piece is a part this
/// text leaves out.
const SHORT_GAP: usize = 3;
/// The fewest words that tell a text from another («كنت ردف النبي» leaves one).
const FEWEST: usize = 3;
/// A text of so few words must have its last one there too.
const SHORT: usize = 8;
/// The least share of a text's words that must stand around a scholar's word on it in a book, and how far around, in
/// letters.
const QUOTED: f64 = 0.6;
const BEFORE: usize = 1800;
const AFTER: usize = 600;
/// How far after its mark a scholar's word is looked for, in letters.
const PASSAGE: usize = 2500;
/// The largest table of the comparison (words by words); a pair above it agrees in nothing.
const LARGEST: usize = 4_000_000;

/// Whose words a matn is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Voice {
    /// the Prophet's, a sacred hadith's, or what has the ruling of his
    Prophet,
    Companion,
    Successor,
}

impl Voice {
    /// The voice of a `<متن نوع="…">`; none for a kind not known.
    fn of(kind: &str) -> Option<Self> {
        match kind {
            "مرفوع" | "قدسي" | "له_حكم_الرفع" => Some(Self::Prophet),
            "موقوف" => Some(Self::Companion),
            "مقطوع" => Some(Self::Successor),
            _ => None,
        }
    }
}

/// A word of a matn as it is compared.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Word {
    /// none agrees with nothing
    voice: Option<Voice>,
    text: String,
}

impl Word {
    fn is(&self, other: &Self) -> bool {
        self.voice.is_some() && self == other
    }
}

/// The words of a hadith's matn that tell it from another: folded, without the words every hadith has.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Matn(Vec<Word>);

/// Words of any hadith, which tell nothing: the prophet's name and the prayer on him, who said it, particles.
const COMMON: &str = " قال فقال قالت فقالت قلت فقلت قالوا فقالوا يقول تقول يقولون رسول نبي الله صلي عليه وسلم سلم عنه عنها \
    عنهما رضي ان انه انها اني انما كان كانت كنت كانوا يكون ثم الي علي في من عن مع هذا هذه ذلك تلك الذي التي الذين ما \
    هو هي هم به بها له لها لهم فيه فيها منه منها منهم اليه عليها عليهم اذا اذ قد لقد حتي او ام اي يا تعالي عز وجل \
    حدثنا اخبرنا سمعت بن ابن ابي ابو كل ";

/// The numbers, in one form each whatever their gender and case.
const NUMBERS: &str = " ثلاث اربع خمس ست سبع ثمان ثماني تسع عشر عشرين ثلاثين اربعين خمسين ستين سبعين ثمانين تسعين ماي \
    الف نصف ربع ثلث اثنين اثنتين ثنتين يومين مرتين ركعتين شهرين سنتين ليلتين ";

const NEGATIONS: [&str; 6] = ["لا", "لم", "لن", "ليس", "لست", "غير"];

fn listed(list: &str, word: &str) -> bool {
    list.split_ascii_whitespace().any(|w| w == word)
}

/// The letters as the comparison reads them: no harakat, one form of alef, hamza, ya and ta marbuta; what is not an
/// Arabic letter is a space.
pub(super) fn folded_words(s: &str) -> Vec<String> {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            'أ' | 'إ' | 'آ' | 'ٱ' => out.push('ا'),
            'ى' | 'ئ' => out.push('ي'),
            'ة' => out.push('ه'),
            'ؤ' => out.push('و'),
            '\u{0610}'..='\u{061A}'
            | '\u{064B}'..='\u{065F}'
            | '\u{0670}'
            | '\u{0640}'
            | '\u{06D6}'..='\u{06ED}' => {}
            'ء'..='ي' => out.push(c),
            _ => out.push(' '),
        }
    }
    out.split_ascii_whitespace().map(str::to_owned).collect()
}

/// A folded word without its و/ف and its article: the same word with either is the same.
fn stem(word: &str) -> &str {
    let len = |w: &str| w.chars().count();
    let mut w = word;
    for p in ["و", "ف"] {
        if let Some(rest) = w.strip_prefix(p)
            && (len(rest) >= 3 || NEGATIONS.contains(&rest))
        {
            w = rest;
            break;
        }
    }
    for p in ["بال", "كال", "لل", "ال"] {
        if let Some(rest) = w.strip_prefix(p)
            && len(rest) >= 3
        {
            return rest;
        }
    }
    w
}

/// A number in its one form, or none for another word.
fn number(word: &str) -> Option<&str> {
    let one = |w| listed(NUMBERS, w).then_some(w);
    one(word).or_else(|| one(word.strip_suffix(['ه', 'ا'])?))
}

/// The words of a text that tell it from another, as they are compared.
fn telling_words(text: &str) -> impl Iterator<Item = String> {
    folded_words(text).into_iter().filter_map(|w| {
        let w = stem(&w);
        let w = number(w).unwrap_or(w);
        (w.chars().count() >= 2 && !listed(COMMON, w)).then(|| w.to_owned())
    })
}

/// Whether words stand in others one after another, whatever is joined to them: «إسناده حسن» in «بإسناد حسن».
fn stands_in(said: &[String], others: &[String]) -> bool {
    let is = |said: &String, other: &String| {
        let bare = |w: &String| w.strip_suffix('ه').unwrap_or(w).to_owned();
        let joined = other.strip_prefix(['و', 'ف', 'ب']).map(str::to_owned);
        let said = bare(said);
        bare(other) == said
            || joined.is_some_and(|o| bare(&o) == said)
            || said.strip_prefix('و').is_some_and(|s| s == bare(other))
    };
    !said.is_empty()
        && others
            .windows(said.len())
            .any(|w| said.iter().zip(w).all(|(s, o)| is(s, o)))
}

impl Matn {
    /// The matn's words in a text's markup (`<متن نوع="…">`, all of them, in their order).
    #[must_use]
    pub fn read(content: &str) -> Self {
        let mut words = Vec::new();
        // the voices of the matns open where the reading is
        let mut open: Vec<Option<Voice>> = Vec::new();
        let mut text = String::new();
        let mut flush = |text: &mut String, voice: Option<Option<Voice>>| {
            if let Some(voice) = voice {
                words.extend(telling_words(text).map(|text| Word { voice, text }));
            }
            text.clear();
        };
        for (i, part) in content.split('<').enumerate() {
            let (tag, after) = match (i, part.split_once('>')) {
                (0, _) | (_, None) => ("", part),
                (_, Some((tag, after))) => (tag, after),
            };
            if tag == "/متن" {
                flush(&mut text, open.last().copied());
                open.pop();
            } else if tag.split_ascii_whitespace().next() == Some("متن") && !tag.ends_with('/') {
                flush(&mut text, open.last().copied());
                let kind = tag
                    .split_once("نوع=\"")
                    .and_then(|(_, k)| k.split_once('"'))
                    .map_or("", |(k, _)| k);
                open.push(Voice::of(kind));
            }
            text.push_str(after);
        }
        flush(&mut text, open.last().copied());
        Self(words)
    }

    /// Whether another text has this one's words, in their order: nearly all of them, no sentence of this one's own
    /// left, and no «لا» or number that is in one of them and not in the other («خيرا ولم يصل عليه» of ماعز is not
    /// «خيرا وصلى عليه»). A yes means "the same hadith, near enough in wording"; a no means only "not sure".
    ///
    /// The answer's `true` says that no word of this text is lacking there.
    #[must_use]
    pub fn found_in(&self, other: &Self) -> Option<bool> {
        self.covered_by(other, COVERED)
    }

    /// Whether a takhreej may name another text for this one's words: they are there, or nearly. As [`Self::found_in`],
    /// with more room for a word said otherwise ([`NEAR`]).
    #[must_use]
    pub fn is_near(&self, other: &Self) -> bool {
        self.covered_by(other, NEAR).is_some()
    }

    fn covered_by(&self, other: &Self, least: f64) -> Option<bool> {
        let (a, b) = (&self.0, &other.0);
        if a.len() < FEWEST {
            let same = a.len() + 1 == FEWEST
                && a.len() == b.len()
                && a.iter().zip(b).all(|(x, y)| x.is(y));
            return same.then_some(true);
        }
        if a.len().saturating_mul(b.len()) > LARGEST || self.shared(other) < least {
            return None;
        }
        let (in_a, in_b) = common_words(a, b);
        let covered = in_a.iter().filter(|&&x| x).count();
        #[allow(clippy::cast_precision_loss)]
        if (covered as f64) < least * a.len() as f64 {
            return None;
        }
        // «احتجم وهو محرم صائم» is not «احتجم وهو محرم»: what a narrator adds is at the end, and is what is argued over
        if a.len() <= SHORT && !in_a[in_a.len() - 1] {
            return None;
        }
        let telling = |w: &Word| NEGATIONS.contains(&w.text.as_str()) || listed(NUMBERS, &w.text);
        let mut added = 0;
        for (w, &found) in a.iter().zip(&in_a) {
            added = if found { 0 } else { added + 1 };
            if added > MOST_ADDED || (!found && telling(w)) {
                return None;
            }
        }
        // a «لا» of the other in a few words of its own among those they share
        let mut from = 0;
        for run in in_b.chunk_by(|x, y| x == y) {
            let words = &b[from..from + run.len()];
            from += run.len();
            if !run[0]
                && run.len() <= SHORT_GAP
                && words.iter().any(|w| NEGATIONS.contains(&w.text.as_str()))
            {
                return None;
            }
        }
        Some(covered == a.len())
    }

    /// Whether another text has this one's words ([`Self::found_in`]).
    #[must_use]
    pub fn is_in(&self, other: &Self) -> bool {
        self.found_in(other).is_some()
    }

    /// Whether the two texts are one in wording: each is in the other. A ruling on one may then be told of the other,
    /// as a ruling on another route.
    #[must_use]
    pub fn is_same(&self, other: &Self) -> bool {
        self.is_in(other) && other.is_in(self)
    }

    /// Whether a passage of a book is about this hadith: most of its words stand around the passage (`ربط` one of
    /// `links`) in the text of the book. The data ties a scholar's word to the hadiths it is about, and in some places
    /// to others («وصححه ابن حبان» of the hadith of زمزم, tied to one on raising the hands), or to a text said
    /// otherwise («من نفس» for «من أقال»). And the scholar's word (`said`) must stand there as it is given: «صحيح» of
    /// «والصحيح : فلا شيء له» was said of a wording, not of the hadith.
    #[must_use]
    pub fn is_quoted_near(&self, content: &str, links: &[i64], said: &str) -> bool {
        if self.0.is_empty() {
            return false;
        }
        let mut plain = String::with_capacity(content.len() / 2);
        let mut at = None;
        for (i, part) in content.split('<').enumerate() {
            match (i, part.split_once('>')) {
                (0, _) | (_, None) => plain.push_str(part),
                (_, Some((tag, after))) => {
                    let link = tag
                        .split_once("ربط=\"")
                        .and_then(|(_, l)| l.split_once('"'))
                        .and_then(|(l, _)| l.trim().parse::<i64>().ok());
                    if at.is_none() && link.is_some_and(|l| links.contains(&l)) {
                        at = Some(plain.len());
                    }
                    plain.push_str(after);
                }
            }
        }
        let Some(at) = at else { return false };
        let passage = plain[at..]
            .char_indices()
            .nth(PASSAGE)
            .map_or(plain.len(), |(i, _)| at + i);
        if !stands_in(&folded_words(said), &folded_words(&plain[at..passage])) {
            return false;
        }
        let from = plain[..at]
            .char_indices()
            .rev()
            .nth(BEFORE - 1)
            .map_or(0, |(i, _)| i);
        let to = plain[at..]
            .char_indices()
            .nth(AFTER)
            .map_or(plain.len(), |(i, _)| at + i);
        let near: HashSet<String> = telling_words(&plain[from..to]).collect();
        let found = self.0.iter().filter(|w| near.contains(&w.text)).count();
        #[allow(clippy::cast_precision_loss)]
        let quoted = found as f64 >= QUOTED * self.0.len() as f64;
        quoted
    }

    /// The share of this text's words that the other has, whatever their order: at least what [`common_words`] finds.
    #[must_use]
    pub fn shared(&self, other: &Self) -> f64 {
        if self.0.is_empty() {
            return 0.0;
        }
        let mut left: Vec<&Word> = other.0.iter().collect();
        left.sort_unstable_by(|a, b| a.text.cmp(&b.text));
        let mut used = vec![false; left.len()];
        let found = self
            .0
            .iter()
            .filter(|w| {
                let from = left.partition_point(|x| x.text < w.text);
                let at = (from..left.len())
                    .take_while(|&i| left[i].text == w.text)
                    .find(|&i| !used[i] && left[i].is(w));
                at.is_some_and(|i| {
                    used[i] = true;
                    true
                })
            })
            .count();
        #[allow(clippy::cast_precision_loss)]
        let share = found as f64 / self.0.len() as f64;
        share
    }

    /// Whether it has no words to compare (a text without a tagged matn).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// The words of the longest common subsequence, in each of the two.
fn common_words(a: &[Word], b: &[Word]) -> (Vec<bool>, Vec<bool>) {
    let width = b.len() + 1;
    // best[i * width + j]: the longest of a[i..] and b[j..]
    let mut best = vec![0u16; (a.len() + 1) * width];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            best[i * width + j] = if a[i].is(&b[j]) {
                best[(i + 1) * width + j + 1] + 1
            } else {
                best[(i + 1) * width + j].max(best[i * width + j + 1])
            };
        }
    }
    let (mut in_a, mut in_b) = (vec![false; a.len()], vec![false; b.len()]);
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        if a[i].is(&b[j]) {
            (in_a[i], in_b[j]) = (true, true);
            i += 1;
            j += 1;
        } else if best[(i + 1) * width + j] >= best[i * width + j + 1] {
            i += 1;
        } else {
            j += 1;
        }
    }
    (in_a, in_b)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn matn(text: &str) -> Matn {
        Matn::read(&format!("<متن نوع=\"مرفوع\">{text}</متن>"))
    }
    fn is_in(a: &str, b: &str) -> bool {
        matn(a).is_in(&matn(b))
    }

    /// مسلم 2132 and those of its group.
    const MUSLIM_2132: &str = "إِنَّ أَحَبَّ أَسْمَائِكُمْ إِلَى اللهِ ، عَبْدُ اللهِ وَعَبْدُ الرَّحْمَنِ .";

    #[test]
    fn the_same_hadith_worded_a_little_otherwise_agrees() {
        assert!(is_in(
            "أحب الأسماء إلى الله عز وجل عبد الله وعبد الرحمن .",
            MUSLIM_2132
        ));
        assert!(is_in(
            "إن أحب أسمائكم إلى الله - تعالى - : عبد الله ، وعبد الرحمن",
            MUSLIM_2132
        ));
        assert!(is_in(
            "إذا مات الإنسان انقطع عنه عمله إلا من ثلاث : إلا من صدقة جارية ، أو علم ينتفع به ، أو ولد صالح يدعو له",
            "إذا مات الإنسان انقطع عنه عمله إلا من ثلاثة : إلا من صدقة جارية ، أو علم ينتفع به ، أو ولد صالح يدعو له"
        ));
        // a short piece of a long hadith is in it
        assert!(is_in(
            "من يرد الله به خيرا يفقهه في الدين",
            "سمعت معاوية وهو يخطب يقول إني سمعت رسول الله يقول من يرد الله به خيرا يفقهه في الدين ، وإنما أنا قاسم ، ويعطي الله"
        ));
    }

    #[test]
    fn a_takhreej_takes_a_wording_that_is_only_near() {
        let bukhari = matn(
            "إنما الأعمال بالنيات ، وإنما لكل امرئ ما نوى ، فمن كانت هجرته إلى دنيا يصيبها ، أو إلى امرأة ينكحها ، \
                            فهجرته إلى ما هاجر إليه",
        );
        let muslim = matn(
            "إنما الأعمال بالنية ، وإنما لامرئ ما نوى ، فمن كانت هجرته إلى الله ورسوله ، فهجرته إلى الله ورسوله ، ومن كانت \
                           هجرته لدنيا يصيبها أو امرأة يتزوجها ، فهجرته إلى ما هاجر إليه",
        );
        assert!(bukhari.is_near(&muslim) && !bukhari.is_in(&muslim));
        // ابن حبان 194 with those of its group: half of it, and other words
        let trust =
            matn("خطبنا رسول الله فقال في الخطبة : لا إيمان لمن لا أمانة له ، ولا دين لمن لا عهد له");
        assert!(trust.is_near(&matn(
            "ما خطبنا نبي الله إلا قال : لا إيمان لمن لا أمانة له ، ولا دين لمن لا عهد له"
        )));
        assert!(!trust.is_near(&matn("لا إيمان لمن لا أمانة له")));
        assert!(!trust.is_near(&matn("المعتدي في الصدقة كمانعها")));
        // a «لا» or a number is still another report
        assert!(
            !matn("لا تسافر المرأة ثلاثين يوما بغير محرم")
                .is_near(&matn("لا تسافر المرأة عشرين يوما بغير محرم"))
        );
    }

    #[test]
    fn another_saying_of_the_same_group_does_not() {
        // مصنف عبد الرزاق 7905 with مسلم 1895
        assert!(!is_in(
            "من فطر صائما ، أطعمه وسقاه ، كان له مثل أجره",
            "من جهز غازيا في سبيل الله فقد غزا ، ومن خلفه في أهله بخير فقد غزا"
        ));
        // صحيح ابن خزيمة 1901 with مسلم 2749
        assert!(!is_in(
            "ثلاثة لا ترد دعوتهم : الصائم حتى يفطر ، وإمام عدل ، ودعوة المظلوم",
            "والذي نفسي بيده لو لم تذنبوا لذهب الله بكم ولجاء بقوم يذنبون فيستغفرون الله فيغفر لهم"
        ));
        // مسند الحميدي 317 with مسلم 364: one hadith, worded too differently to be sure of
        assert!(!is_in(
            "ما على أهل هذه لو أخذوا إهابها فدبغوه فانتفعوا به",
            "ألا أخذتم إهابها فاستمتعتم به"
        ));
    }

    #[test]
    fn a_long_text_that_holds_a_short_one_of_muslim_is_not_muslims() {
        let long = "من صام رمضان ثم أتبعه ستا من شوال كان كصيام الدهر ، ومن تصدق بصدقة في ليلة منه أعطاه ربه قصرا من \
                    ياقوتة حمراء وكتب لوالديه أجر سبعين نبيا";
        let short = "من صام رمضان ثم أتبعه ستا من شوال كان كصيام الدهر";
        assert!(!is_in(long, short));
        assert!(is_in(short, long));
        assert!(!matn(short).is_same(&matn(long)));
    }

    #[test]
    fn a_sentence_added_to_a_long_text_is_not_covered_by_the_rest() {
        let hadith = "بني الإسلام على شهادة لا إله إلا الله وإقام الصلاة وإيتاء الزكاة وحج البيت وصوم رمضان والجهاد \
                      والصدقة والهجرة والنصيحة للمسلمين والأمانة والوفاء بالعهد وصلة الأرحام وإكرام الضيف وإطعام الطعام";
        let added = format!("{hadith} ومسح رأس اليتيم يلين القلب القاسي");
        assert!(is_in(hadith, hadith));
        assert!(!is_in(&added, hadith));
    }

    #[test]
    fn a_no_or_a_number_that_differs_is_another_report() {
        // ماعز: صحيح ابن حبان against البخاري 6820
        let a = "فلما أذلقته الحجارة فر ، فأدرك فرجم حتى مات ، فقال له النبي صلى الله عليه وسلم خيرا ولم يصل عليه";
        let b = "فلما أذلقته الحجارة فر ، فأدرك فرجم حتى مات ، فقال له النبي صلى الله عليه وسلم خيرا ، وصلى عليه";
        assert!(!is_in(a, b));
        assert!(!is_in(b, a));
        assert!(!is_in(
            "لا تسافر المرأة ثلاثين يوما بغير محرم",
            "لا تسافر المرأة عشرين يوما بغير محرم"
        ));
        assert!(is_in(
            "ولا تسافر المرأة ثلاثا إلا مع محرم",
            "لا تسافر المرأة ثلاثة إلا مع محرم"
        ));
    }

    #[test]
    fn the_words_of_a_companion_are_not_the_prophets() {
        let words = "العلم بالتعلم والحلم بالتحلم";
        let companion = Matn::read(&format!("<متن نوع=\"موقوف\">{words}</متن>"));
        assert!(!matn(words).is_in(&companion));
        assert!(!companion.is_in(&matn(words)));
        assert!(companion.is_in(&companion));
        // a sacred hadith and a raised one are both the Prophet's
        assert!(matn(words).is_in(&Matn::read(&format!("<متن نوع=\"قدسي\">{words}</متن>"))));
        // a kind not known agrees with nothing, itself included
        let unknown = Matn::read(&format!("<متن>{words}</متن>"));
        assert!(!unknown.is_empty() && !unknown.is_in(&unknown));
    }

    #[test]
    fn a_text_without_a_tagged_matn_agrees_with_nothing() {
        let plain = Matn::read("<حديث>حدثنا <راوي ربط=\"1\">مالك</راوي> عن نافع عن ابن عمر</حديث>");
        assert!(plain.is_empty());
        assert!(!plain.is_in(&plain));
        assert!(!matn("أحب الأسماء عبد الله وعبد الرحمن").is_in(&plain));
    }

    #[test]
    fn a_matn_of_too_few_words_needs_the_very_same_ones() {
        assert!(is_in(
            "كان يوتر على راحلته",
            "كان رسول الله صلى الله عليه وسلم يوتر على راحلته"
        ));
        assert!(!is_in("كان يقنت في الصبح", "كان يقنت في الصبح والمغرب"));
        assert!(!is_in(
            "كنت ردف النبي صلى الله عليه وسلم",
            "كان ردف النبي من عرفة إلى المزدلفة"
        ));
    }

    #[test]
    fn a_word_added_at_the_end_of_a_short_text_is_not_covered() {
        // مسند أحمد with البخاري 1835; سنن الدارقطني with مسلم 1656
        let fasting = matn("احتجم وهو محرم صائم");
        assert!(!fasting.is_in(&matn("احتجم رسول الله صلى الله عليه وسلم وهو محرم")));
        let vow = matn("أن عمر قال إني نذرت أن أعتكف يوما قال اعتكف وصم");
        assert!(!vow.is_in(&matn(
            "أن عمر سأل قال إني نذرت أن أعتكف يوما فكيف ترى قال اذهب فاعتكف يوما"
        )));
        // every word is there, or one is said otherwise inside
        let trials = matn("ما تركت بعدي فتنة أضر على الرجال من النساء");
        assert_eq!(trials.found_in(&trials), Some(true));
        let more = matn("ما تركت بعدي في الناس فتنة أضر على الرجال من النساء");
        assert_eq!(more.found_in(&trials), Some(false));
    }

    #[test]
    fn a_books_passage_is_on_the_hadith_whose_words_stand_around_it() {
        let hands = matn("لا ترفع الأيدي إلا في سبع مواطن حين يفتتح الصلاة وحين يدخل المسجد الحرام");
        let zamzam = matn("خير ماء على وجه الأرض ماء زمزم فيه طعام الطعم وشفاء السقم");
        let book = "<مسألة>عن ابن عباس <متن ربط=\"1\">خَيْرُ مَاءٍ عَلَى وَجْهِ الْأَرْضِ مَاءُ زَمْزَمَ ، فيه طعام من الطعم وشفاء السقم</متن> \
                    رواه الطبراني و<قول ربط=\" 7 \" نوع=\"حكم\">صححه ابن حبان</قول></مسألة>";
        assert!(zamzam.is_quoted_near(book, &[7], "صححه"));
        assert!(!hands.is_quoted_near(book, &[7], "صححه"));
        assert!(!zamzam.is_quoted_near(book, &[8], "صححه"));
        // his word as given, and not «الصحيح»
        assert!(!zamzam.is_quoted_near(book, &[7], "صحيح"));
        assert!(!zamzam.is_quoted_near(&book.replace("صححه", "والصحيح عن"), &[7], "صحيح"));
        assert!(zamzam.is_quoted_near(&book.replace("صححه", "بإسناد حسن"), &[7], "إسناده حسن"));
        // the hadith far before the passage is another's
        let far = book.replace(
            " رواه",
            &format!(" {} رواه", "وفي الباب كلام طويل ".repeat(120)),
        );
        assert!(!zamzam.is_quoted_near(&far, &[7], "صححه"));
        assert!(!Matn::default().is_quoted_near(book, &[7], "صححه"));
    }

    #[test]
    fn the_matn_is_read_from_its_elements_whatever_they_hold() {
        let read = Matn::read(
            "حدثنا مالك <متن ربط=\"1\" نوع=\"مرفوع\"><طرف>إنما <غريب ربط=\"2\">الأع</غريب>مال</طرف> بالنيات</متن> رواه \
             <متن نوع=\"موقوف\">ونوى</متن><متنوع نوع=\"مرفوع\">آخر</متنوع>",
        );
        let texts: Vec<&str> = read.0.iter().map(|w| w.text.as_str()).collect();
        assert_eq!(texts, ["اعمال", "نيات", "نوي"]);
        assert_eq!(read.0[2].voice, Some(Voice::Companion));
    }
}
