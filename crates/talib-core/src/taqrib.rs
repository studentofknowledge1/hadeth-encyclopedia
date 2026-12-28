//! A narrator's grade, read from Ibn Hajar's words in the Taqrib (`narrator.rank_ibn_hajar`, free text worded 1,396
//! ways): the twelve ranks of his introduction, gathered into the grades the screens colour. Al-Dhahabi's words
//! (`rank_dhahabi`) stand in only where Ibn Hajar gives none (49 narrators). Other critics quoted in the text
//! («وثقه العجلي») do not grade: only Ibn Hajar's own word does, so such a narrator has no grade.
//!
//! The ranks (Taqrib, introduction): 1 the Companions; 2 ثقة ثقة، ثقة حافظ…; 3 ثقة، متقن، ثبت، عدل; 4 صدوق، لا بأس به;
//! 5 صدوق يهم، سيء الحفظ، يخطئ، تغير بأخرة، and صدوق with another reservation (له مناكير) or an innovation; 6 مقبول،
//! لين الحديث; 7 مستور، مجهول الحال; 8 ضعيف; 9 مجهول; 10 متروك، واهي الحديث، ساقط; 11 متهم بالكذب; 12 كذاب، وضاع.
//!
//! The rank shown stays his; the colour ([`Grade`]) follows the kind of reservation in his words: rank 5 is
//! yellow, orange or red by it, rank 10 red when he was left for a fault
//! of precision only, and a few narrators are red by name or by Ibn Hajar's own gradings of chains ([`verdict_for`]).
//! Seventeen narrators have a grade and rank decided for them by id ([`DECIDED_BY_ID`]), the
//! rank changed with the colour where the two would disagree.

use serde::Serialize;

/// The grade a dot shows: what the narrator's own hadith is worth, read from the kind of reservation in Ibn Hajar's
/// words, not from the Taqrib rank alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Grade {
    /// Rank 1 (white).
    Companion,
    /// Companionship said with doubt: «يقال له صحبة»، «مختلف في صحبته» (white, dashed).
    CompanionDisputed,
    /// Ranks 2–3, also with tadlis or irsal; «وثقه الأئمة» (green): sahih.
    Thiqa,
    /// Rank 4, and rank 5 with a light lapse (يهم، له أوهام، يخطئ), an innovation or irsal (yellow): hasan by itself.
    Saduq,
    /// Rank 5 with many errors, a poor or changed memory, tadlis, odd or denounced reports; rank 6 (orange): hasan
    /// only with support.
    Lesser,
    /// Ranks 7 and 9 (grey).
    Majhul,
    /// Rank 8; rank 5 with a fault of precision made heavy («جدا»، لم يتميز، «فترك» from mixing up); rank 10 left for
    /// precision only; a صدوق Ibn Hajar calls weak in his own gradings, and those decided by name (red).
    Weak,
    /// Rank 10 with no reason of precision, ranks 11–12 (black).
    Rejected,
    /// No grade in Ibn Hajar's (or al-Dhahabi's) words: either the Taqrib has no entry for him or its entry gives no
    /// rank (see [`Verdict::by`]).
    None,
}

/// Who graded the narrator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[schema(as = GradeCritic)]
#[serde(rename_all = "snake_case")]
pub enum Critic {
    IbnHajar,
    Dhahabi,
    /// al-Sakhawi, in al-Daw' al-Lami' (the men after the Siyar: Ibn Hajar himself).
    Sakhawi,
}

/// The book a grade was read from, when it is not the Taqrib (or al-Dhahabi's grade the data gives with it): the
/// opening of the narrator's entry in Ibn Hajar's Lisan al-Mizan, al-Dhahabi's Siyar or al-Sakhawi's al-Daw' al-Lami'.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[schema(as = GradeSource)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    Lisan,
    Siyar,
    Daw,
}

/// A narrator's grade, the Taqrib rank it comes from, and whose words it was read from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
pub struct Verdict {
    pub grade: Grade,
    /// 1–12; none for a disputed companionship and when there is no grade.
    pub rank: Option<u8>,
    /// Whose words it was read from. With [`Grade::None`]: [`Critic::IbnHajar`] when the Taqrib has an entry for him
    /// (Ibn Hajar's words or his tabaqa) that gives no rank, none when the Taqrib does not name him.
    pub by: Option<Critic>,
    /// Lisan al-Mizan or the Siyar, when the grade was read there (none: the Taqrib's words).
    pub from: Option<Source>,
}

impl Verdict {
    /// Not in the Taqrib, and no grade from al-Dhahabi.
    pub const NONE: Self = Self {
        grade: Grade::None,
        rank: None,
        by: None,
        from: None,
    };
    /// In the Taqrib, but its entry gives no rank: Ibn Hajar's words quote another critic («وثقه العجلي») or describe
    /// him without grading him, or the entry has his tabaqa only.
    pub const UNRANKED: Self = Self {
        grade: Grade::None,
        rank: None,
        by: Some(Critic::IbnHajar),
        from: None,
    };
}

/// Whether the narrator compiled one of the encyclopedia's books.
pub fn is_compiler(conn: &rusqlite::Connection, id: i64) -> rusqlite::Result<bool> {
    conn.prepare_cached("SELECT ?1 > 0 AND EXISTS (SELECT 1 FROM book WHERE compiler_id = ?1)")?
        .query_row([id], |r| r.get(0))
}

/// The usual colour of a Taqrib rank; [`grade_of`] reads the words for ranks 5 and 10.
fn grade_of_rank(rank: u8) -> Grade {
    match rank {
        1 => Grade::Companion,
        2 | 3 => Grade::Thiqa,
        4 => Grade::Saduq,
        5 | 6 => Grade::Lesser,
        7 | 9 => Grade::Majhul,
        8 => Grade::Weak,
        10..=12 => Grade::Rejected,
        _ => Grade::None,
    }
}

/// The text folded for matching: no diacritics or tatweel, punctuation as spaces, أإآ→ا، ى→ي، ة→ه, one space between
/// words and one at each end (so ` ثقه ` matches a whole word).
#[must_use]
pub fn fold(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push(' ');
    let mut space = true;
    for c in text.chars() {
        let c = match c {
            '\u{064B}'..='\u{0652}' | '\u{0670}' | '\u{0640}' => continue,
            'أ' | 'إ' | 'آ' => 'ا',
            'ى' => 'ي',
            'ة' => 'ه',
            c if c.is_whitespace() || c.is_ascii_punctuation() || "،؛؟«»–—".contains(c) => {
                ' '
            }
            c => c,
        };
        if c == ' ' {
            if !space {
                out.push(' ');
            }
            space = true;
        } else {
            out.push(c);
            space = false;
        }
    }
    if !space {
        out.push(' ');
    }
    out
}

fn has(s: &str, words: &[&str]) -> bool {
    words.iter().any(|w| s.contains(w))
}

/// The words that make a Companion.
fn companion(s: &str) -> bool {
    has(
        s,
        &[
            " صحابي",
            " صحابيه",
            " الصحابي ",
            " له صحبه",
            " لها صحبه",
            " له رؤيه",
            " لها رؤيه",
            " صحبه ",
            " صحبته ",
            " الصحابه",
            "ام المؤمنين",
            "شهد بدرا",
            "احد العشره",
            "مسلمه الفتح",
            " بدري",
            " عقبي",
            "من البدريين",
            "من المهاجرين",
            "من الطلقاء",
            "قديم اسلامه",
            " صحب ",
            " وصحب ",
            " اسلم عام",
            " اسلم يوم",
            " قبيل الفتح",
            "ربيبه النبي",
            " السابقين",
            " النقباء",
            " وفاده",
            "بنت رسول الله",
            "خليفه رسول الله",
            "ابن عم رسول الله",
            // men he describes by what makes them Companions, without the word: الحسين، حسان بن ثابت، أبو قتادة، عبد
            // الله بن حذافة، العباس، هند بن أبي هالة، أبو الحمراء، حنظلة بن حذيم
            "سبط رسول الله",
            "شاعر رسول الله",
            " شهد احدا",
            " قدماء المهاجرين",
            " عم النبي",
            " ربيب النبي",
            " مولي النبي",
            " وفد مع ابيه",
        ],
    )
}

/// «اختلف في شهوده بدرا» (يزيد بن ثابت, 7057): what is disputed is his being at Badr, not that he is a Companion.
const ONLY_BADR_DISPUTED: &str = "اختلف في شهوده بدرا";

/// What takes «صدوق» or «لا بأس به» (rank 4) down to rank 5, «من قصر عن درجة الرابعة قليلا» (the introduction): a
/// fault in his narrations, his memory or his care, or an innovation. Folded words (see [`fold`]).
const RESERVATIONS: [&str; 54] = [
    // errors: يخطئ، يهم، له أوهام (the introduction's words), and the like
    "يخطئ",
    "اخطا",
    " خطا ",
    "يهم",
    " وهم",
    "اوهام",
    "الوهم",
    "كثير الخطا",
    "يغلط",
    "غلط",
    "اغلاط",
    "اغاليط",
    // his narrations: مناكير (denounced reports) and غرائب (odd ones), as يغرب; ربما خالف and مضطرب الحديث (they go
    // against those of the reliable men); يصحف (misreads his written texts). Not «له أفراد», reports he alone has, which
    // Ibn Hajar also says of men he calls ثقة (أبان بن يزيد، زيد بن أبي أنيسة): it is no fault in itself
    "مناكير",
    "يغرب",
    "غرائب",
    "خالف",
    "مضطرب",
    "يصحف",
    // his memory: سيء الحفظ (the introduction's words; also spelt سيئ), ضعيف الحفظ، في حفظه شيء، لم يكن بالحافظ
    "سيء الحفظ",
    "سييء",
    "سيئ",
    "ضعيف الحفظ",
    "حفظه شيء",
    "لم يكن بالحافظ",
    // it changed or was mixed late: تغير بأخرة (the introduction's words), اختلط، خلط، ساء حفظه، صار كتابه أثبت من
    // حفظه، يتلقن (he took what he was prompted), أدخل عليه ما ليس من حديثه، فيه غفلة
    "تغير",
    "اختلط",
    "خلط",
    "ساء حفظه",
    "اثبت من حفظه",
    "يتلقن",
    "يلقن",
    "ما ليس من حديثه",
    "غفله",
    // light weakness
    "لين",
    "ضعف",
    // what he leaves out of his chains: يدلس، يرسل (and التدليس، الإرسال، مراسيل)
    "دلس",
    "تدليس",
    "يرسل",
    "ارسال",
    "مراسيل",
    // an innovation (the introduction: التشيع والقدر والنصب والإرجاء والتجهم)
    "رمي",
    "يتشيع",
    "شيعي",
    "تشيع",
    "ناصبي",
    "نصب",
    "قدر",
    "ارجاء",
    "مرجئ",
    "بدع",
    "خارجي",
    "الخوارج",
    "راي جهم",
    "تجهم",
];

/// Rank-5 words that make his hadith weak (red), all faults of precision (ضبط): a fault made heavier by «جدا»
/// («سيئ الحفظ جدا»، «اختلط جدا»), reports that cannot be told apart («لم يتميز حديثه»), a hadith left or fallen
/// because of a mixing up or a scribe («اختلط بآخره فترك»، «فسقط حديثه»), a severe weakness («ضعف شديد») and a weak
/// memory («ضعيف الحفظ», rank 8's word). Folded words (see [`fold`]).
const RED_RESERVATIONS: [&str; 9] = [
    " جدا ",
    "لم يتميز",
    " ترك ",
    " فترك ",
    "تركوه",
    " يترك ",
    "سقط حديثه",
    "ضعف شديد",
    "ضعيف الحفظ",
];

/// Rank-5 words that make his hadith hasan only with support (orange): «ومتى توبع السيئ الحفظ … والمختلط … والمدلس …
/// صار حديثهم حسنا لا لذاته» (Nuzhat al-Nazar). Many errors, a memory with something in it or poor, a late change or a
/// mixing, prompting and heedlessness, tadlis, odd, denounced, contrary or confused reports, light weakness in Ibn
/// Hajar's own word, and a charge of lying another critic makes that he does not take up. What is left of rank 5 is
/// hasan by itself (yellow): a light lapse (يهم، له أوهام، ربما وهم، يخطئ، ربما أخطأ، يغلط), an innovation, irsal.
/// Folded words (see [`fold`]).
const ORANGE_RESERVATIONS: [&str; 40] = [
    // many errors
    "يخطئ كثيرا",
    "كثير الخطا",
    "خطا كثير",
    "كثير الغلط",
    "كثير الوهم",
    "يهم كثيرا",
    "كثير الاوهام",
    "اوهام كثيره",
    "وهم كثير",
    // «كثير الإرسال والأوهام»
    "والاوهام",
    // his memory, and its change late in life
    "في حفظه شيء",
    "حفظه لين",
    "لين الحفظ",
    "لم يكن بالحافظ",
    "سيء الحفظ",
    "سيئ الحفظ",
    "سييء الحفظ",
    "اثبت من حفظه",
    "ساء حفظه",
    "اختلط",
    "تغير",
    "خلط",
    "خولط",
    "تلقن",
    "يلقن",
    "غفله",
    "ما ليس من حديثه",
    // tadlis (not irsal alone: «صدوق يرسل» is hasan by itself)
    "دلس",
    "تدليس",
    // his narrations: odd ones, denounced ones, against those of the reliable, confused, misread
    "يغرب",
    "غرائب",
    "مناكير",
    "خالف",
    "مضطرب",
    "اضطراب",
    "يصحف",
    // light weakness, in Ibn Hajar's own word
    " لين ",
    "ليس بالقوي",
    // the noun («في حديثه عن قتادة ضعف»), not «ضُعِّف بلا مستند» (see NOT_HIS_FAULT)
    " ضعف ",
    // another critic's charge of lying, which Ibn Hajar reports without taking it up («وكذبه عبد الله بن نافع في
    // دعواه …»، «نسبه ابن نمير إلى الكذب»): not black, as he still calls him صدوق
    "كذب",
];

/// Words of a rank-5 entry that look like a fault but are not his: another's mix-up of him with the man before («غلط من
/// خلطه بالذي قبله»), a teacher's change («سماعه من ابن عيينة بعد أن تغير»), a confusion in one set of reports only
/// («اختلطت عليه أحاديث أبي هريرة», Ibn Ajlan), another's weakening of him («ضُعِّف بلا مستند»، «ضعف بسبب روايته عن
/// نوفل»), and charges Ibn Hajar himself rejects («رمي بسرقة الحديث ولم يقع ذلك له», يحيى بن أكثم 6890; «أفرط
/// الجوزجاني فكذبه»).
const NOT_HIS_FAULT: [&str; 7] = [
    "من خلطه",
    "بعد ان تغير",
    "اختلطت عليه",
    " ضعف بلا ",
    " ضعف بسبب ",
    "رمي بسرقه الحديث ولم يقع ذلك له",
    "افرط الجوزجاني فكذبه",
];

/// Rank-10 words that name a fault of precision (ضبط) as the reason he was left: «احترقت كتبه فحدث من حفظه فاشتد
/// غلطه», a mixing up, a change of memory, prompting, a severe weakness.
const PRECISION_FAULTS: [&str; 14] = [
    "اختلط",
    "تغير",
    "خلط",
    "كتبه",
    "غلط",
    "يخطئ",
    " خطا",
    "وهم",
    "حفظه",
    "الحفظ",
    "يتلقن",
    "يلقن",
    "غفله",
    "ضعف شديد",
];

/// Words that touch his integrity (عدالة): a charge of lying or forging, stealing hadith, tadlis, an innovation. With
/// one of them a rank-10 narrator stays black, whatever his precision.
const INTEGRITY_FAULTS: [&str; 10] = [
    "كذب", "وضع", "اتهم", "متهم", "رمي", "رماه", "سرق", "دلس", "شيعي", "بدع",
];

/// Ibn Hajar's own words, without another critic's he quotes («لكن قال أبو حاتم: كانت فيه غفلة») and without the words
/// that look like a fault but are not his ([`NOT_HIS_FAULT`]).
fn own_words(s: &str) -> String {
    let own = [" قال ", " وقال "]
        .iter()
        .filter_map(|w| s.find(w))
        .min()
        .map_or(s, |end| &s[..=end]);
    let mut own = own.to_owned();
    for w in NOT_HIS_FAULT {
        own = own.replace(w, " ");
    }
    own
}

/// The colour of a Taqrib rank read with Ibn Hajar's words (folded): the kind of his reservation, not the rank
/// alone. Rank 5 is red with a fault of precision made heavy
/// ([`RED_RESERVATIONS`]), orange with one that needs support ([`ORANGE_RESERVATIONS`]), else yellow (a light lapse, an
/// innovation, irsal). Rank 6 is orange. Rank 10 is red when the reason he was left is a fault of precision only
/// ([`PRECISION_FAULTS`], none of [`INTEGRITY_FAULTS`]), else black.
fn grade_of(rank: u8, s: &str) -> Grade {
    match rank {
        5 => {
            let own = own_words(s);
            if has(&own, &RED_RESERVATIONS) {
                Grade::Weak
            } else if has(&own, &ORANGE_RESERVATIONS) {
                Grade::Lesser
            } else {
                Grade::Saduq
            }
        }
        10 if has(s, &PRECISION_FAULTS) && !has(s, &INTEGRITY_FAULTS) => Grade::Weak,
        _ => grade_of_rank(rank),
    }
}

/// «اتهموه بسرقة الحديث» (يحيى بن عبد الحميد الحماني, 6946): a charge of stealing hadith, not of lying. It gives no
/// Taqrib rank, and the colour red.
const STEALING_HADITH: &str = "اتهموه بسرقه الحديث";

/// Narrators decided red by name though their Taqrib words alone are orange: قرة بن عبد
/// الرحمن (5203, «صدوق له مناكير»: the critics al-Dhahabi quotes weaken him, and Muslim has him once, only paired) and
/// رواد بن الجراح (2026, «اختلط بآخره فترك»).
pub const RED_BY_NAME: [i64; 2] = [5203, 2026];

/// The «وهو ضعيف» list: narrators the Taqrib calls «صدوق …» (rank 4 or 5) whom Ibn Hajar calls weak
/// in his own grading of a chain they are in («فيه فلان وهو ضعيف»، «فلان ضعيف»), named right before his words:
/// (narrator, the judgment that is the evidence). Derived from the data and checked by hand; the real-data test
/// `taqrib_real` derives it again.
pub const WEAK_IN_HIS_JUDGMENTS: [(i64, i64); 19] = [
    // أبو إسرائيل إسماعيل بن خليفة الملائي: «وفيه أبو إسماعيل الملائي وهو ضعيف»
    (654, 496042),
    // حجاج بن أرطاة: «حجاج بن أرطاة ضعيف»
    (1309, 96),
    // الحسين بن زيد بن علي: «في إسناده حسين بن زيد وهو ضعيف»
    (1471, 499810),
    // حنش بن المعتمر: «حنش ضعيف»
    (1676, 502335),
    // سالم بن أبي حفصة: «وسالم ضعيف»
    (2240, 499369),
    // سفيان بن وكيع: «في إسناده سفيان بن وكيع وهو ضعيف»
    (2482, 77851),
    // شعبة مولى ابن عباس: «وفيه شعبة مولى ابن عباس وهو ضعيف»
    (2781, 494526),
    // صالح مولى التوأمة: «وفيه صالح مولى التوأمة وهو ضعيف»
    (2869, 494232),
    // عبد الأعلى بن عامر الثعلبي: «وعبد الأعلى ضعيف»
    (3159, 499917),
    // عبد الله بن بديل: «فيه عبد الله بن بديل وهو ضعيف»
    (3579, 12969),
    // عبد الله بن لهيعة: «ابن لهيعة ضعيف»
    (3868, 12987),
    // عطية بن سعد العوفي: «عطية ضعيف»
    (4406, 12137),
    // قيس بن الربيع: «قيس ضعيف من قبل حفظه»
    (5244, 17917),
    // ليث بن أبي سليم: «ليث ضعيف»
    (5347, 306),
    // محمد بن ثابت العبدي: «وفيه محمد بن ثابت وهو ضعيف»
    (5518, 266155),
    // محمد بن جابر: «محمد بن جابر ضعيف»
    (5526, 49654),
    // محمد بن عبد الرحمن بن أبي ليلى: «ومحمد بن عبد الرحمن بن أبي ليلى ضعيف»
    (5717, 496696),
    // مسلم بن خالد الزنجي: «فيه مسلم بن خالد وهو ضعيف»
    (6117, 12954),
    // سويد بن إبراهيم أبو حاتم: «وفي إسناده سويد أبو حاتم وهو ضعيف»
    (10208, 494948),
];

/// Whether the decisions by name or Ibn Hajar's own gradings of chains make the
/// narrator red.
#[must_use]
pub fn red_by_name(id: i64) -> bool {
    RED_BY_NAME.contains(&id) || WEAK_IN_HIS_JUDGMENTS.iter().any(|&(n, _)| n == id)
}

/// Decisions on single narrators whose words leave a question open, for these only: (narrator, grade, rank). Each
/// replaces the grade and the rank his words give, so the rank the card shows agrees with the colour; no wording rule
/// changed, and every other narrator keeps his verdict (the real-data test `taqrib_real` checks both).
pub const DECIDED_BY_ID: [(i64, Grade, Option<u8>); 17] = [
    // «صدوق ربما خالف»: an occasional contrary report, the measure of «ربما وهم», so yellow, not orange;
    // the contrary report is shadhdh, the rest hasan by itself. Rank 5 stays
    // الخليل بن عمر بن إبراهيم
    (1827, Grade::Saduq, Some(5)),
    // سيف بن عبيد الله
    (2725, Grade::Saduq, Some(5)),
    // صباح بن محارب
    (2872, Grade::Saduq, Some(5)),
    // عبد الرحمن بن ثروان
    (3259, Grade::Saduq, Some(5)),
    // عثمان بن فرقد
    (4314, Grade::Saduq, Some(5)),
    // قبيصة بن عقبة
    (5178, Grade::Saduq, Some(5)),
    // سوار بن عمارة
    (9013, Grade::Saduq, Some(5)),
    // a charge of lying another critic makes and Ibn Hajar only reports: his own word decides.
    // عثمان بن عبد الرحمن الطرائفي, «صدوق … فضعف بسبب ذلك حتى نسبه ابن نمير إلى الكذب»: the weakness comes, on his
    // own account, from whom he narrated from; orange only through «كذب», so yellow, rank 5 stays
    (4294, Grade::Saduq, Some(5)),
    // الحارث الأعور, «كذبه الشعبي في رأيه … وفي حديثه ضعف»: the charge is narrowed to his opinion, and Ibn Hajar calls
    // him «ضعيف» in his gradings; red with rank 8's word «ضعف», not black rank 12
    (1227, Grade::Weak, Some(8)),
    // يحيى بن عمرو بن مالك النكري, «ضعيف، ويقال: إن حماد بن زيد كذبه»: his own word is «ضعيف», rank 8, red
    (6975, Grade::Weak, Some(8)),
    // «ضعيف جدا»: the same words as «ضعف شديد», red when no integrity fault is named; rank 10 stays (red at
    // rank 10 is a fault of precision). جويبر بن سعيد (1190) stays black: Ibn Hajar calls him «متروك» three times
    // سويد بن عبد العزيز
    (2705, Grade::Weak, Some(10)),
    // محمد بن كامل العماني
    (10880, Grade::Weak, Some(10)),
    // عبد الرزاق بن عمر الدمشقي, «متروك الحديث عن الزهري، لين في غيره»: a ترك limited to one teacher, from
    // lost books and confusion, a fault of precision: red, rank 10 stays
    (8694, Grade::Weak, Some(10)),
    // two opposed critics quoted with no choice of his own: the middle, «لين الحديث» (as al-Bukhari and Abu
    // Hatim say), rank 6, orange.
    // عبد الصمد بن حبيب, «ضعفه أحمد، وقال ابن معين: لا بأس به» (yellow, rank 5, from the parsing of «لا بأس به»)
    (3458, Grade::Lesser, Some(6)),
    // مزيدة بن جابر, «ضعفه أبو زرعة، ومشاه أحمد» (red, rank 8)
    (10967, Grade::Lesser, Some(6)),
    // عبد الله بن زياد بن سمعان, «متروك، اتهمه بالكذب أبو داود وغيره»: the charge of lying is reported from
    // several and not rejected, so rank 11 (the man accused of lying), not 10; black either way
    (3662, Grade::Rejected, Some(11)),
    // صالح بن أبي مريم, «وثقه ابن معين والنسائي، وأغرب ابن عبد البر فقال: لا يحتج به»: Ibn
    // Hajar calls Ibn Abd al-Barr's weakening odd («أغرب»), so it is not his verdict. Without it the words give what
    // «وثقه ابن معين والنسائي» gives: another critic's word, no rank (not red, rank 8)
    (2837, Grade::None, None),
];

/// The grade and rank decided for the narrator by id ([`DECIDED_BY_ID`]), if any.
#[must_use]
pub fn decided_by_id(id: i64) -> Option<(Grade, Option<u8>)> {
    DECIDED_BY_ID
        .iter()
        .find(|&&(n, _, _)| n == id)
        .map(|&(_, grade, rank)| (grade, rank))
}

/// The folded words `s` without each word a negation of its being proven stands before: «لم يثبت تكذيبه» drops
/// «تكذيبه». Only for the charges of lying: «لم تثبت صحبته» must still say the companionship is in doubt.
fn without_rejected(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut words = s.split(' ').peekable();
    while let Some(word) = words.next() {
        if matches!(word, "لم" | "لا" | "ولم" | "ولا")
            && words
                .peek()
                .is_some_and(|w| matches!(*w, "يثبت" | "تثبت" | "يصح"))
        {
            words.next();
            words.next();
            continue;
        }
        out.push_str(word);
        out.push(' ');
    }
    // fold's leading space stays, so « كذبه » still matches the first word
    out
}

/// The rank one critic's words give: `Ok(Some(rank))`, `Ok(None)` for no grade, `Err(())` for a disputed
/// companionship.
fn rank_of(text: &str) -> Result<Option<u8>, ()> {
    let s = fold(text);
    if s.trim().is_empty() {
        return Ok(None);
    }
    // a charge of lying Ibn Hajar rejects is no charge: «لم يثبت تكذيبه» (عكرمة, 4458)
    let charge = without_rejected(&s);
    if has(
        &charge,
        &[" كذاب", "وضاع", " يضع ", "كذبوه", " كذبه ", "تكذيبه"],
    ) {
        return Ok(Some(12));
    }
    if has(
        &charge,
        &[
            "متهم بالكذب",
            "اتهم بالكذب",
            "متهم بالوضع",
            "اتهم بالوضع",
            "اتهموه بالكذب",
            "اتهموه بالوضع",
        ],
    ) || (has(&charge, &[" رمي ", " رماه ", " رموه "]) && has(&charge, &["بالكذب", "بالوضع"]))
    {
        return Ok(Some(11));
    }
    if has(
        &s,
        &[
            " متروك",
            " واهي",
            " ساقط",
            "ضعيف جدا",
            " تركوه",
            " تركه ",
            "ليس بشيء",
            " منكر الحديث",
        ],
    ) {
        return Ok(Some(10));
    }
    if s.contains(ONLY_BADR_DISPUTED) {
        return Ok(Some(1));
    }
    if companion(&s) {
        let doubt = [
            "يقال",
            "مختلف",
            "اختلف",
            "قيل",
            "لا تصح",
            "لم تثبت",
            "وهم من",
            "زعم",
            "ما احسب",
            "مخضرم",
        ];
        let Some(at) = doubt.iter().filter_map(|w| s.find(w)).min() else {
            return Ok(Some(1));
        };
        // the words before the doubt are Ibn Hajar's own: «ثقة، ويقال: له صحبة» is thiqa, «صحابي، وقيل: لا صحبة
        // له» a Companion; with nothing before it the companionship itself is in doubt
        let before = &s[..at];
        if companion(before) {
            return Ok(Some(1));
        }
        if let Ok(Some(rank)) = rank_of(before) {
            return Ok(Some(rank));
        }
        return Err(());
    }
    // «X، وإلا فـY» (or «فهو Y»): who he is is in doubt, and the fallback Ibn Hajar names, Y, is the grade
    if let Some((_, tail)) = s.split_once(" والا ف") {
        let tail = tail.strip_prefix("هو ").unwrap_or(tail);
        if let Ok(Some(rank)) = rank_of(tail) {
            return Ok(Some(rank));
        }
    }
    // a negation before the word it negates: «ليس بثقة» is not thiqa
    if has(&s, &["ليس بثقه", "ليس بالحافظ", "لا يحتج"]) {
        return Ok(Some(8));
    }
    if has(&s, &["ليس بالقوي", "ليس بالمتين"]) {
        // «صدوق ليس بالقوي» stays a qualified saduq; alone it is light weakness, beside لين الحديث (rank 6)
        return Ok(Some(if s.contains(" صدوق") { 5 } else { 6 }));
    }
    // «حافظ له أوهام» is a qualified saduq; «ثقة حافظ شهير، وله أوهام» stays thiqa
    if s.contains(" حافظ") && !s.contains(" ثقه") && has(&s, &["اوهام", "يهم", "يخطئ"])
    {
        return Ok(Some(5));
    }
    if has(
        &s,
        &[
            " ثقه ثقه",
            " ثقه ثبت",
            " ثقه حافظ",
            " ثقه متقن",
            " ثقه حجه",
            " اوثق",
            " امام ",
            " امير المؤمنين",
            " ثبت حجه",
            " حافظ ثبت",
            " حافظ متقن",
            " ثقه امام",
            " حافظ ثقه",
            " ثقه ضابط",
            " ثقه مامون",
            " ثقه جليل",
            " احد الحفاظ",
            " احد الائمه",
            " احد الاعلام",
            " الحافظ ",
            " الامام ",
            " جبل الحفظ",
            " الاثبات",
            " حافظ مكثر",
        ],
    ) {
        return Ok(Some(2));
    }
    // «وثقه الأئمة»، «وثقه الجمهور»: not another critic's word but Ibn Hajar's own summary of a consensus, so thiqa
    // (أبان بن صالح, 11); with a reservation of his own after it (الحارث بن عمير, 1236: «وفي أحاديثه مناكير … فلعله
    // تغير حفظه في الآخر») a qualified one, rank 5; «مجمع على ثقته» (عبيد بن عمير, 4129) is the same consensus. «قال
    // ابن عبد البر: أجمعوا على ثقته» (3612) is not: another critic's report of it
    if has(&s, &[" وثقه الائمه ", " وثقه الجمهور ", " مجمع علي ثقته "])
    {
        return Ok(Some(if has(&s, &RESERVATIONS) { 5 } else { 3 }));
    }
    // «ثبت في كتابه»، «ثبت في شعبة»، «ثبت في القراءة»: firm in one thing only, not his grade («صدوق، ثبت في شعبة» is
    // saduq)
    if has(
        &s.replace(" ثبت في ", " "),
        // «كان ثبتا عابدا فاضلا» (سالم بن عبد الله, 2249), «من ثقات الأمراء» (المهلب, 6386)
        &[" ثقه ", " ثبت ", " ثبتا ", " متقن", " عدل ", " من ثقات "],
    ) {
        // «وثقه النسائي»، «ذكره ابن حبان في الثقات»: another critic's word, not Ibn Hajar's grade
        if has(&s, &["وثقه", "ذكره ابن حبان", " وثق "]) && !s.starts_with(" ثقه")
        {
            return Ok(None);
        }
        return Ok(Some(3));
    }
    // rank 4's words with a reservation of Ibn Hajar's own on his narrations, his memory or his creed are rank 5
    // («ما به بأس», يعقوب بن محمد بن طحلاء, 7171; «لا بأس بحديثه من رواية ابنه», شبيب بن سعيد, 2736)
    if s.contains(" صدوق") || has(&s, &["لا باس به", "ليس به باس", "ما به باس", "لا باس بحديثه"])
    {
        return Ok(Some(if has(&s, &RESERVATIONS) { 5 } else { 4 }));
    }
    if has(
        &s,
        &[
            " مقبول",
            " مقبوله",
            "لين الحديث",
            " لين ",
            "فيه لين",
            " لينه",
        ],
    ) {
        return Ok(Some(6));
    }
    if has(
        &s,
        &[
            "مستور",
            "مجهول الحال",
            "لا يعرف حال",
            "لا تعرف حال",
            "لا يدري حال",
        ],
    ) {
        return Ok(Some(7));
    }
    if has(&s, &[" ضعيف", " ضعفوه", "فيه ضعف", " ضعفه "]) {
        return Ok(Some(8));
    }
    // «سيء الحفظ» alone, without صدوق: among the lightest words of jarh, with لين (Nuzhat al-Nazar: «وأسهلها: فلان لين،
    // أو سيئ الحفظ، أو فيه أدنى مقال»), so rank 6
    if has(&s, &["سيء الحفظ", "سيئ الحفظ", "سييء الحفظ"]) {
        return Ok(Some(6));
    }
    if has(
        &s,
        &[
            " مجهول",
            " لا يعرف",
            " ولا يعرف",
            " لا تعرف",
            "لا يدري من هو",
            "لا يدرى",
            " يكاد يعرف",
            " لا اعرف امها ",
        ],
    )
        // his own «لا أعرفه», not «قال النسائي: لا أعرفه»; nor «لا أعرف له رواية», which is no word on the man
        || (s.contains(" لا اعرفه ") && !s.contains(" قال "))
    {
        return Ok(Some(9));
    }
    Ok(None)
}

fn verdict_by(text: &str, by: Critic) -> Option<Verdict> {
    match rank_of(text) {
        Ok(Some(rank)) => Some(Verdict {
            grade: grade_of(rank, &fold(text)),
            rank: Some(rank),
            by: Some(by),
            from: None,
        }),
        Err(()) => Some(Verdict {
            grade: Grade::CompanionDisputed,
            rank: None,
            by: Some(by),
            from: None,
        }),
        // no rank, but a colour: «اتهموه بسرقة الحديث» is no accusation of lying
        Ok(None) if fold(text).contains(STEALING_HADITH) => Some(Verdict {
            grade: Grade::Weak,
            rank: None,
            by: Some(by),
            from: None,
        }),
        Ok(None) => None,
    }
}

/// A narrator's verdict, as [`verdict`] reads it from the words, with the decisions by name and
/// Ibn Hajar's own gradings of chains (the «وهو ضعيف» list): a narrator the Taqrib calls «صدوق …» whom
/// they make weak is red, his rank unchanged. Then the decisions by id ([`DECIDED_BY_ID`]) replace
/// the grade and the rank.
#[must_use]
pub fn verdict_for(
    id: i64,
    ibn_hajar: Option<&str>,
    dhahabi: Option<&str>,
    tabaqa: Option<&str>,
) -> Verdict {
    let v = verdict_by_lists(id, ibn_hajar, dhahabi, tabaqa);
    match decided_by_id(id) {
        Some((grade, rank)) => Verdict { grade, rank, ..v },
        None => v,
    }
}

/// [`verdict_for`] without the decisions by id: the words, the decisions by name and the «وهو ضعيف»
/// list. What [`DECIDED_BY_ID`] replaces (the real-data test compares the two).
#[must_use]
pub fn verdict_by_lists(
    id: i64,
    ibn_hajar: Option<&str>,
    dhahabi: Option<&str>,
    tabaqa: Option<&str>,
) -> Verdict {
    let v = verdict(ibn_hajar, dhahabi, tabaqa);
    if matches!(v.grade, Grade::Saduq | Grade::Lesser) && red_by_name(id) {
        Verdict {
            grade: Grade::Weak,
            ..v
        }
    } else {
        v
    }
}

/// A narrator's verdict read from the words alone: Ibn Hajar's words, else (when he gives no words at all) al-Dhahabi's; the Taqrib's tabaqa
/// «صحابي» makes a Companion when the words give no grade. With no grade, [`Verdict::UNRANKED`] when the Taqrib has an
/// entry for him (his words or his tabaqa), else [`Verdict::NONE`].
#[must_use]
pub fn verdict(ibn_hajar: Option<&str>, dhahabi: Option<&str>, tabaqa: Option<&str>) -> Verdict {
    let ibn_hajar = ibn_hajar.map(str::trim).filter(|t| !t.is_empty());
    let tabaqa = tabaqa.map(str::trim).filter(|t| !t.is_empty());
    let found = match ibn_hajar {
        Some(t) => verdict_by(t, Critic::IbnHajar),
        None => dhahabi.and_then(|t| verdict_by(t, Critic::Dhahabi)),
    }
    // «له رؤية» stands in the tabaqa of a few men whose words only quote another critic (عبد الله بن الحارث بن نوفل,
    // 3612): it is Ibn Hajar's own, and makes a Companion there as it does in the words
    .or_else(|| {
        tabaqa
            .filter(|t| companion(&fold(t)))
            .and_then(|t| verdict_by(t, Critic::IbnHajar))
    });
    // the Taqrib's first tabaqa is the Companions: his words then describe him («أمير المؤمنين») rather than grade
    // him, unless they put the companionship itself in doubt
    if tabaqa.is_some_and(|t| t.contains("صحاب"))
        && found.is_none_or(|v| v.grade != Grade::CompanionDisputed)
    {
        return Verdict {
            grade: Grade::Companion,
            rank: Some(1),
            by: found.and_then(|v| v.by),
            from: None,
        };
    }
    found.unwrap_or(if ibn_hajar.is_some() || tabaqa.is_some() {
        Verdict::UNRANKED
    } else {
        Verdict::NONE
    })
}

/// Where an entry stops being the critic's own words about the man: a quote of another (قال، لينه، ولكنه) or the
/// list of those he heard from or who heard from him (سمع، روى، حدث), whose names carry titles (الحافظ) of others.
const ENTRY_ENDS: [&str; 14] = [
    " قال ",
    " وقال ",
    " قاله ",
    " لينه ",
    " ولكنه ",
    " لكنه ",
    " سمع ",
    " وسمع ",
    " روي ",
    " يروي ",
    " حدث ",
    " وحدث ",
    " اجاز ",
    " واجاز ",
];
/// Words that weaken or reject: with one of them the entry's opening is read as the Taqrib's words are.
const ENTRY_WEAK: [&str; 13] = [
    " ضعيف",
    " متروك ",
    " كذاب ",
    " وضاع ",
    " منكر ",
    " لين ",
    " ليس بثقه ",
    " ليس بالقوي ",
    " مجهول ",
    " لا يعرف ",
    " متهم ",
    " واه",
    " ساقط ",
];
/// A thiqa's words in an entry's opening (titles a biography gives an imam of hadith).
const ENTRY_THIQA: [&str; 9] = [
    " ثقه ",
    " الثقه ",
    " ثبت ",
    " الثبت ",
    " حجه ",
    " الحجه ",
    "حافظ ",
    " امام ",
    " ائمه ",
];

/// The grade in the opening of a biography (Lisan al-Mizan, the Siyar): what the critic says of the man before he
/// quotes another or lists the men of his chains. A weakening word reads as in the Taqrib, else صدوق is saduq, else a
/// thiqa's title (الحافظ، الثبت، الإمام) is thiqa; nothing found, no grade.
#[must_use]
pub fn entry_grade(text: &str) -> Grade {
    let folded = fold(text);
    let head = ENTRY_ENDS
        .iter()
        .filter_map(|w| folded.find(w))
        .min()
        .map_or(folded.as_str(), |end| &folded[..=end]);
    if ENTRY_WEAK.iter().any(|w| head.contains(w)) {
        return match rank_of(head) {
            Ok(Some(rank)) => grade_of(rank, head),
            _ => Grade::None,
        };
    }
    if head.contains(" صدوق ") {
        Grade::Saduq
    } else if ENTRY_THIQA.iter().any(|w| head.contains(w)) {
        Grade::Thiqa
    } else {
        Grade::None
    }
}

/// Ibn Hajar's words on the narrators whose entry in the Taqrib the data has, but not in `narrator.rank_ibn_hajar`:
/// (narrator, the entry's node, his words there). Most are linked to their entry and the words were left out of the
/// column; six (4683, 3449, 3082, 6474, 3148, 7864) are not linked to it, and were matched by hand (name, kunya or
/// nisba, tabaqa and date). The real-data test `taqrib_real` checks that each entry says the words.
///
/// Left out on purpose, as the entry is another man's: عامر بن إبراهيم (14663, d. 306; the entry is his grandfather's,
/// 3063, d. 201) and محمد بن القاسم الأسدي (10868; Fitr and Ibn Abi Shayba are the men of 5881, «كذبوه», not of the
/// «صدوق» of the seventh tabaqa).
pub const WORDS_IN_THE_ENTRY: [(i64, i64, &str); 38] = [
    // graded, and shown without a grade
    (3133, 513_837, "ثقة حافظ"),
    (3187, 515_212, "لين الحديث"),
    (14607, 520_411, "صدوق"),
    (8867, 531_244, "لا تعرف"),
    (9323, 521_093, "مجهول"),
    (9329, 514_844, "ضعيف"),
    (9999, 510_100, "مجهول"),
    (188, 526_256, "قيل : هو شهاب بن خراش ، وإلا فمجهول"),
    (11254, 526_184, "قيل : هو الذي قبله ، وإلا فمجهول"),
    (9220, 531_238, "لا أعرف أمها"),
    (15305, 528_891, "صحابي"),
    (3138, 513_839, "عم النبي صلى الله عليه وسلم ، مشهور"),
    (11096, 523_501, "ربيب النبي صلى الله عليه وسلم"),
    (6721, 525_608, "مولى النبي صلى الله عليه وسلم وخادمه"),
    (
        8975,
        510_226,
        "وفد مع أبيه وجده وهو صغير على النبي صلى الله عليه وسلم",
    ),
    (16143, 525_308, "مستور"),
    // graded, and not linked to their entry
    (4683, 517_914, "صدوق"),
    (3449, 515_972, "ثقة"),
    (7864, 509_584, "صدوق يهم"),
    // graded by al-Dhahabi's words though Ibn Hajar has his own
    (3082, 513_656, "صدوق يخطئ"),
    (6474, 522_871, "مقبول"),
    (3148, 513_869, "صدوق عابد"),
    (3127, 513_807, "ثقة"),
    (3882, 525_502, "مجهول"),
    (3120, 513_786, "أحد النقباء ، بدري ، مشهور"),
    (3068, 513_620, "صحابي مشهور"),
    (3078, 513_642, "أحد العشرة ، أسلم قديما ، وشهد بدرا ، مشهور"),
    (3043, 513_570, "صحابي"),
    (3021, 513_694, "صحابي"),
    (2554, 530_605, "لها صحبة وأحاديث"),
    (3019, 513_537, "من كبار الصحابة ، شهد بدرا"),
    (3064, 513_616, "له صحبة"),
    (3103, 513_723, "صحابي"),
    (3073, 513_634, "صحابي"),
    (3088, 513_670, "يقال : له صحبة"),
    (3146, 513_865, "صحابي مشهور"),
    (3104, 513_725, "صحابي"),
    (3061, 513_684, "صحابي"),
];

/// Ibn Hajar's words on the narrator: the data's column, else those of his entry ([`WORDS_IN_THE_ENTRY`]). Every
/// reader of `rank_ibn_hajar` passes through here, so the card, the lists and the chain tree say the same.
#[must_use]
pub fn his_words(id: i64, column: Option<String>) -> Option<String> {
    if column.as_deref().is_some_and(|w| !w.trim().is_empty()) {
        return column;
    }
    WORDS_IN_THE_ENTRY
        .iter()
        .find(|&&(n, _, _)| n == id)
        .map(|&(_, _, words)| words.to_owned())
        // an empty column stays empty (e2e/routes)
        .or(column)
}

/// Whether the data links the narrator to an entry of the Taqrib: he is in the book, even if it gives him no rank.
fn has_taqrib_entry(conn: &rusqlite::Connection, id: i64) -> rusqlite::Result<bool> {
    conn.prepare_cached(
        "SELECT EXISTS (SELECT 1 FROM narrator_biography_source s JOIN node n ON n.id = s.service_node_id \
         JOIN book b ON b.id = n.book_id WHERE s.narrator_id = ?1 AND b.title = ?2)",
    )?
    .query_row(rusqlite::params![id, TAQRIB], |r| r.get(0))
}

/// [`Verdict::NONE`] says «not in the Taqrib»; of a man the data links to an entry there it is not true.
fn unranked_if_in_the_taqrib(
    conn: &rusqlite::Connection,
    id: i64,
    v: Verdict,
) -> rusqlite::Result<Verdict> {
    if v == Verdict::NONE && has_taqrib_entry(conn, id)? {
        return Ok(Verdict::UNRANKED);
    }
    Ok(v)
}

/// A narrator with no grade in the Taqrib nor al-Dhahabi's, who compiled one of the encyclopedia's books (al-Hakim,
/// al-Tabarani, al-Bayhaqi, …, after the Taqrib's men): the grade of his entry in Ibn Hajar's Lisan al-Mizan, else in
/// al-Dhahabi's Siyar, else in al-Sakhawi's al-Daw' al-Lami': the entries the data links him to. Others keep the verdict they have.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn or_from_biography(
    conn: &rusqlite::Connection,
    id: i64,
    v: Verdict,
) -> rusqlite::Result<Verdict> {
    if v.grade != Grade::None {
        return Ok(v);
    }
    let v = unranked_if_in_the_taqrib(conn, id, v)?;
    if !is_compiler(conn, id)? {
        return Ok(v);
    }
    let mut stmt = conn.prepare_cached(
        "SELECT b.title, t(n.content) FROM narrator_biography_source s JOIN node n ON n.id = s.service_node_id \
         JOIN book b ON b.id = n.book_id WHERE s.narrator_id = ?1 AND b.title IN (?2, ?3, ?4)",
    )?;
    let mut entries: Vec<(Source, String)> = stmt
        .query_map(rusqlite::params![id, LISAN, SIYAR, DAW], |r| {
            let title: String = r.get(0)?;
            let text: Option<String> = r.get(1)?;
            let source = match title.as_str() {
                LISAN => Source::Lisan,
                SIYAR => Source::Siyar,
                _ => Source::Daw,
            };
            Ok((source, text.unwrap_or_default()))
        })?
        .collect::<rusqlite::Result<_>>()?;
    // Ibn Hajar first, then al-Dhahabi, then al-Sakhawi
    entries.sort_by_key(|(source, _)| *source as u8);
    for (source, text) in entries {
        let plain = without_tags(&text);
        let grade = entry_grade(&plain);
        if grade != Grade::None {
            return Ok(Verdict {
                grade,
                rank: None,
                by: Some(match source {
                    Source::Lisan => Critic::IbnHajar,
                    Source::Siyar => Critic::Dhahabi,
                    Source::Daw => Critic::Sakhawi,
                }),
                from: Some(source),
            });
        }
    }
    Ok(v)
}

/// The text of a markup cell without its tags (their attributes name other men).
fn without_tags(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut inside = false;
    for c in text.chars() {
        match c {
            '<' => inside = true,
            '>' if inside => {
                inside = false;
                out.push(' ');
            }
            _ if !inside => out.push(c),
            _ => {}
        }
    }
    out.replace("&quot;", " ")
}

/// The books' titles in the data.
const TAQRIB: &str = "تقريب التهذيب";
const LISAN: &str = "لسان الميزان";
const SIYAR: &str = "سير أعلام النبلاء";
const DAW: &str = "الضوء اللامع";

/// A narrator's verdict, with Ibn Hajar's own words on him in the Taqrib it was read from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NarratorVerdict {
    pub id: i64,
    pub verdict: Verdict,
    /// Ibn Hajar's words as the Taqrib has them («ثقة حافظ», «صدوق يخطئ»), trimmed; none when it has none.
    pub rank_ibn_hajar: Option<String>,
}

/// The verdicts of narrators by id, with Ibn Hajar's words, for a list that shows many at once; an unknown id is left
/// out.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn verdicts_of(
    conn: &rusqlite::Connection,
    ids: &[i64],
) -> rusqlite::Result<Vec<NarratorVerdict>> {
    use rusqlite::OptionalExtension;
    let mut stmt = conn.prepare_cached(
        "SELECT rank_ibn_hajar, rank_dhahabi, tabaqa FROM narrator WHERE id = ?1",
    )?;
    let mut out = Vec::with_capacity(ids.len());
    for &id in ids {
        let row: Option<(Option<String>, Option<String>, Option<String>)> = stmt
            .query_row([id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .optional()?;
        if let Some((h, d, t)) = row {
            let h = his_words(id, h);
            let v = verdict_for(id, h.as_deref(), d.as_deref(), t.as_deref());
            out.push(NarratorVerdict {
                id,
                verdict: or_from_biography(conn, id, v)?,
                rank_ibn_hajar: h.map(|w| w.trim().to_owned()).filter(|w| !w.is_empty()),
            });
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rank(text: &str) -> Option<u8> {
        verdict(Some(text), None, None).rank
    }
    fn grade(text: &str) -> Grade {
        verdict(Some(text), None, None).grade
    }

    #[test]
    fn the_twelve_ranks_of_the_introduction() {
        assert_eq!(rank("صحابي"), Some(1));
        assert_eq!(rank("ثقة ثبت"), Some(2));
        assert_eq!(rank("ثقة"), Some(3));
        assert_eq!(rank("صدوق"), Some(4));
        assert_eq!(rank("لا بأس به"), Some(4));
        assert_eq!(rank("صدوق يهم"), Some(5));
        assert_eq!(rank("صدوق رمي بالقدر"), Some(5));
        assert_eq!(rank("مقبول"), Some(6));
        assert_eq!(rank("لين الحديث"), Some(6));
        assert_eq!(rank("مستور"), Some(7));
        assert_eq!(rank("ضعيف"), Some(8));
        assert_eq!(rank("مجهول"), Some(9));
        assert_eq!(rank("متروك"), Some(10));
        assert_eq!(rank("متهم بالكذب"), Some(11));
        assert_eq!(rank("كذاب"), Some(12));
    }

    #[test]
    fn the_wordings_that_were_read_as_no_grade() {
        // سالم بن عبد الله بن عمر: the accusative of «ثبت»
        assert_eq!(
            rank("كان ثبتا عابدا فاضلا ، كان يشبه بأبيه في الهدي والسمت"),
            Some(3)
        );
        assert_eq!(rank("من ثقات الأمراء ، وكان عارفا بالحرب"), Some(3));
        assert_eq!(rank("ما به بأس ."), Some(4));
        assert_eq!(
            grade("لا بأس بحديثه من رواية ابنه أحمد عنه ، لا من رواية ابن وهب"),
            Grade::Saduq
        );
        assert_eq!(rank("ولا يعرف"), Some(9));
        assert_eq!(rank("لا أعرفه"), Some(9));
        // another critic's word, or no word on the man, still gives none
        assert_eq!(grade("قال النسائي : لا أعرفه"), Grade::None);
        assert_eq!(grade("لا أعرف له رواية"), Grade::None);
        assert_eq!(grade("ذكره ابن حبان في ثقات التابعين"), Grade::None);
    }

    #[test]
    fn a_companion_described_without_the_word_is_one() {
        for words in [
            "سبط رسول الله صلى الله عليه وسلم وريحانته ، حفظ عنه",
            "شاعر رسول الله صلى الله عليه وسلم",
            "شهد أحدا وما بعدها",
            "من قدماء المهاجرين",
            "عم النبي صلى الله عليه وسلم ، مشهور",
            "اختلف في شهوده بدرا .",
        ] {
            assert_eq!(rank(words), Some(1), "{words}");
        }
        // «له رؤية» in the tabaqa, when the words only quote another
        let v = verdict(
            Some("قال ابن عبد البر : أجمعوا على ثقته"),
            None,
            Some("له رؤية"),
        );
        assert_eq!((v.grade, v.by), (Grade::Companion, Some(Critic::IbnHajar)));
        // his own grade in the words goes before the tabaqa
        assert_eq!(
            verdict(Some("ثقة"), None, Some("يقال : له رؤية")).rank,
            Some(3)
        );
    }

    #[test]
    fn his_words_come_from_the_entry_when_the_column_has_none() {
        assert_eq!(his_words(3133, None).as_deref(), Some("ثقة حافظ"));
        assert_eq!(
            his_words(3133, Some(" ".into())).as_deref(),
            Some("ثقة حافظ")
        );
        assert_eq!(
            his_words(3133, Some("صدوق".into())).as_deref(),
            Some("صدوق")
        );
        assert_eq!(his_words(1, None), None);
        // no entry: the column as the data has it
        assert_eq!(his_words(1, Some(String::new())).as_deref(), Some(""));
    }

    #[test]
    fn diacritics_and_punctuation_do_not_matter() {
        assert_eq!(rank("ثِقَةٌ، فَقِيهٌ."), Some(3));
        assert_eq!(rank("صَدُوقٌ"), Some(4));
    }

    #[test]
    fn the_user_s_decisions_on_the_doubtful_wordings() {
        assert_eq!(grade("منكر الحديث"), Grade::Rejected);
        assert_eq!(rank("ليس بالقوي"), Some(6));
        assert_eq!(grade("يقال له صحبة"), Grade::CompanionDisputed);
        assert_eq!(grade("مختلف في صحبته"), Grade::CompanionDisputed);
        assert_eq!(grade("وثقه العجلي"), Grade::None);
        assert_eq!(grade("ذكره ابن حبان في الثقات"), Grade::None);
        assert_eq!(rank("يحتمل أن يكون فلانا وإلا فمجهول"), Some(9));
        assert_eq!(rank("ثقة ، ويقال : له صحبة"), Some(3));
        assert_eq!(rank("صحابي ، وقيل : لا صحبة له"), Some(1));
        assert_eq!(
            grade("مختلف في صحبته ، وقال العجلي : تابعي ثقة"),
            Grade::CompanionDisputed
        );
    }

    #[test]
    fn after_a_doubt_on_who_he_is_the_fallback_ibn_hajar_names_is_the_grade() {
        // «X، وإلا فـY»: the grade is Y, whatever X names
        assert_eq!(
            rank("قيل : هو سعيد بن هانئ الخولاني ، وقيل : حريز بن عثمان ، وإلا فمقبول"),
            Some(6)
        );
        assert_eq!(rank("يحتمل أن يكون ابن أبي سمينة ، وإلا فهو مقبول"), Some(6));
        assert_eq!(rank("يحتمل أن يكون الذي قبله وإلا فمستور"), Some(7));
        assert_eq!(rank("هو عمار الدهني ، وإلا فمجهول الحال"), Some(7));
        assert_eq!(rank("قيل: هو ابن عمرو بن جرير، وإلا فهو .مجهول"), Some(9));
        assert_eq!(rank("يقال : هو مصدع ، وإلا فهو مجهول"), Some(9));
        // a companionship in doubt stays a disputed companionship
        assert_eq!(
            grade("يقال : له صحبة ، وإلا فمجهول"),
            Grade::CompanionDisputed
        );
    }

    #[test]
    fn the_grade_word_need_not_come_first() {
        assert_eq!(
            grade("ثقة حافظ فقيه , إمام حجة إلا أنه تغير حفظه بأخرة"),
            Grade::Thiqa
        );
        assert_eq!(
            grade("الفقيه ، إمام دار الهجرة ، رأس المتقنين"),
            Grade::Thiqa
        );
        assert_eq!(
            grade("الحافظ ، ثقة ثبت ، لكنه تغير قليلا بآخره"),
            Grade::Thiqa
        );
        assert_eq!(rank("فقيه ، صدوق له أوهام"), Some(5));
        assert_eq!(rank("مخضرم ، ثقة ، مكثر"), Some(3));
        assert_eq!(rank("صدوق ، ليس بالقوي"), Some(5));
        assert_eq!(rank("صدوق يخطئ"), Some(5));
        assert_eq!(rank("مقبول."), Some(6));
        assert_eq!(rank("فيه ضعف"), Some(8));
        assert_eq!(grade("صحابية"), Grade::Companion);
        assert_eq!(grade("له ولأبيه صحبة"), Grade::Companion);
    }

    #[test]
    fn saduq_with_a_reservation_of_his_own_is_rank_5() {
        // his narrations (قرة بن عبد الرحمن, 5203; ربيعة بن سيف, 1971)
        assert_eq!(rank("صدوق له مناكير"), Some(5));
        assert_eq!(rank("صدوق ، له مناكير"), Some(5));
        assert_eq!(rank("زاهد ، صدوق ، روى مناكير كثيرة يتفرد بها"), Some(5));
        assert_eq!(rank("صدوق له غرائب"), Some(5));
        assert_eq!(rank("صدوق ربما خالف"), Some(5));
        assert_eq!(rank("صدوق يخالف"), Some(5));
        assert_eq!(rank("صدوق مضطرب الحديث"), Some(5));
        assert_eq!(rank("صدوق كان يصحف"), Some(5));
        // errors
        assert_eq!(rank("صدوق له أغلاط"), Some(5));
        assert_eq!(rank("صدوق له أغاليط"), Some(5));
        assert_eq!(rank("صدوق له خطأ كثير"), Some(5));
        assert_eq!(rank("صدوق ، كثير الوهم"), Some(5));
        // his memory, also as it changed
        assert_eq!(rank("صدوق سيئ الحفظ"), Some(5));
        assert_eq!(rank("صدوق، ضعيف الحفظ"), Some(5));
        assert_eq!(rank("صدوق في حفظه شيء"), Some(5));
        assert_eq!(rank("صدوق ، لم يكن بالحافظ"), Some(5));
        assert_eq!(rank("صدوق كُفَّ فساء حفظه"), Some(5));
        assert_eq!(
            rank("صدوق ، كان يحفظ , ثم كبر فصار كتابه أثبت من حفظه"),
            Some(5)
        );
        assert_eq!(
            rank("صدوق مقرئ ، كبر فصار يتلقن فحديثه القديم أصح"),
            Some(5)
        );
        assert_eq!(rank("صدوق في روايته عن أهل بلده ، مخلط في غيرهم"), Some(5));
        assert_eq!(rank("صدوق ، كانت فيه غفلة"), Some(5));
        assert_eq!(
            rank("صدوق ، لكن كان ابنه محمد يدخل عليه ما ليس من حديثه"),
            Some(5)
        );
        // his chains and his creed, as يدلس، يرسل، رمي بالقدر
        assert_eq!(rank("صدوق كثير التدليس والإرسال"), Some(5));
        assert_eq!(rank("صدوق ، ربما دلس"), Some(5));
        assert_eq!(rank("صدوق ، روى مراسيل"), Some(5));
        assert_eq!(rank("صدوق ، نسب لرأي جهم"), Some(5));
        assert_eq!(rank("صدوق إلا أنه كان على مذهب الخوارج"), Some(5));
        // لا بأس به is rank 4's other word: the same reservations take it down
        assert_eq!(rank("لا بأس به ، رمي بالنصب"), Some(5));
        assert_eq!(rank("لا بأس به ، وقد عيب بالتشيع"), Some(5));
        assert_eq!(rank("لا بأس به ، فقيه"), Some(4));
    }

    #[test]
    fn saduq_with_no_fault_of_his_own_stays_rank_4() {
        // reports he alone has: Ibn Hajar says it of men he calls ثقة too
        assert_eq!(rank("صدوق له أفراد"), Some(4));
        assert_eq!(rank("ثقة له أفراد"), Some(3));
        // praise, his learning, a gap in a chain, and others' words he rejects
        assert_eq!(rank("صدوق يحفظ"), Some(4));
        assert_eq!(rank("صدوق حافظ"), Some(4));
        assert_eq!(rank("صدوق عابد"), Some(4));
        assert_eq!(rank("صدوق ، عالم بالأنساب وغيرها"), Some(4));
        assert_eq!(rank("صدوق إلا أنه لم يسمع من أبيه"), Some(4));
        assert_eq!(rank("صدوق ، تكلم فيه الأزدي بغير حجة"), Some(4));
        assert_eq!(rank("صدوق ، ووهم من ذكره في الصحابة"), Some(4));
        // the name أبو الخطاب is no خطأ
        assert_eq!(rank("صدوق ، روى عنه أبو الخطاب"), Some(4));
    }

    #[test]
    fn a_word_said_of_one_thing_only_is_not_his_grade() {
        // ثقة with أوهام stays thiqa (عثمان بن أبي شيبة); حافظ with them alone is a qualified saduq
        assert_eq!(
            rank("ثقة حافظ شهير ، وله أوهام . وقيل : كان لا يحفظ القرآن"),
            Some(2)
        );
        assert_eq!(rank("حافظ له أوهام"), Some(5));
        // firm in one thing only
        assert_eq!(rank("صدوق , ثبت في شعبة"), Some(4));
        assert_eq!(rank("صدوق ، ثبت في القراءة"), Some(4));
        assert_eq!(
            rank("صدوق كثير الغلط ، ثبت في كتابه ، وكانت فيه غفلة"),
            Some(5)
        );
        assert_eq!(rank("ثقة ثبت"), Some(2));
    }

    // The kinds of reservation, one by one, with the Taqrib's own strings: the colour follows
    // the kind of reservation, the rank stays his.

    #[test]
    fn green_thiqa_also_with_tadlis_or_irsal() {
        assert_eq!(grade("ثقة"), Grade::Thiqa);
        assert_eq!(grade("ثقة ، وكان يدلس شديدا"), Grade::Thiqa);
        assert_eq!(grade("ثقة يرسل"), Grade::Thiqa);
        assert_eq!(grade("ثقة ثبت ، لكنه يدلس ويرسل"), Grade::Thiqa);
    }

    #[test]
    fn green_the_consensus_ibn_hajar_sums_up_is_his_own_thiqa() {
        // أبان بن صالح (11): not another critic's word, as «وثقه العجلي» is
        let v = verdict(Some("وثقه الأئمة"), None, None);
        assert_eq!((v.rank, v.grade), (Some(3), Grade::Thiqa));
        // عبيد بن عمير (4129): the same consensus in other words
        let v = verdict(Some("مجمع على ثقته"), None, None);
        assert_eq!((v.rank, v.grade), (Some(3), Grade::Thiqa));
        assert_eq!(grade("وثقه العجلي"), Grade::None);
        // another critic's report of a consensus is still his word, not Ibn Hajar's (3612)
        assert_eq!(grade("قال ابن عبد البر : أجمعوا على ثقته"), Grade::None);
    }

    #[test]
    fn yellow_rank_4() {
        assert_eq!(grade("صدوق"), Grade::Saduq);
        assert_eq!(grade("لا بأس به"), Grade::Saduq);
    }

    #[test]
    fn yellow_a_light_lapse() {
        for text in [
            "صدوق يهم",
            "صدوق له أوهام",
            "صدوق ربما وهم",
            "صدوق يخطئ",
            "صدوق ربما أخطأ",
            "صدوق يغلط",
        ] {
            assert_eq!((rank(text), grade(text)), (Some(5), Grade::Saduq), "{text}");
        }
    }

    #[test]
    fn yellow_an_innovation_only() {
        for text in [
            "صدوق رمي بالقدر",
            "صدوق يتشيع",
            "صدوق في الحديث إلا أنه شيعي غالي",
        ] {
            assert_eq!((rank(text), grade(text)), (Some(5), Grade::Saduq), "{text}");
        }
    }

    #[test]
    fn yellow_irsal() {
        assert_eq!(
            (rank("صدوق يرسل"), grade("صدوق يرسل")),
            (Some(5), Grade::Saduq)
        );
    }

    #[test]
    fn yellow_a_hafiz_with_lapses() {
        assert_eq!(
            (rank("حافظ له أوهام"), grade("حافظ له أوهام")),
            (Some(5), Grade::Saduq)
        );
    }

    #[test]
    fn orange_many_errors() {
        for text in [
            "صدوق يخطئ كثيرا",
            "صدوق ، يخطئ كثيرا",
            "صدوق كثير الغلط",
            "صدوق ، كثير الوهم",
            "صدوق ، يهم كثيرا",
        ] {
            assert_eq!(
                (rank(text), grade(text)),
                (Some(5), Grade::Lesser),
                "{text}"
            );
        }
    }

    #[test]
    fn orange_something_in_his_memory() {
        assert_eq!(grade("صدوق في حفظه شيء"), Grade::Lesser);
        assert_eq!(grade("صدوق ، في حفظه لين"), Grade::Lesser);
    }

    #[test]
    fn orange_poor_memory_without_jiddan() {
        assert_eq!(
            (rank("صدوق سيء الحفظ"), grade("صدوق سيء الحفظ")),
            (Some(5), Grade::Lesser)
        );
        assert_eq!(
            (rank("سيء الحفظ"), grade("سيء الحفظ")),
            (Some(6), Grade::Lesser)
        );
    }

    #[test]
    fn orange_a_mixing_up_or_a_change() {
        assert_eq!(grade("صدوق اختلط"), Grade::Lesser);
        assert_eq!(grade("صدوق ، خلط بعد احتراق كتبه"), Grade::Lesser);
        assert_eq!(
            grade("صدوق في روايته عن أهل بلده ، مخلط في غيرهم"),
            Grade::Lesser
        );
        assert_eq!(
            grade("صدوق , وروايته عن عكرمة خاصة مضطربة , وقد تغير بأخرة ، فكان ربما يلقن"),
            Grade::Lesser
        );
    }

    #[test]
    fn orange_tadlis() {
        assert_eq!(grade("صدوق يدلس"), Grade::Lesser);
    }

    #[test]
    fn orange_odd_reports() {
        assert_eq!(grade("صدوق يغرب"), Grade::Lesser);
    }

    #[test]
    fn orange_denounced_reports() {
        assert_eq!(grade("صدوق له مناكير"), Grade::Lesser);
        assert_eq!(
            grade("زاهد ، صدوق ، روى مناكير كثيرة يتفرد بها"),
            Grade::Lesser
        );
    }

    #[test]
    fn orange_rank_6() {
        for text in ["مقبول", "لين الحديث", "ليس بالقوي"] {
            assert_eq!(
                (rank(text), grade(text)),
                (Some(6), Grade::Lesser),
                "{text}"
            );
        }
    }

    #[test]
    fn grey_ranks_7_and_9() {
        assert_eq!(grade("مستور"), Grade::Majhul);
        assert_eq!(grade("مجهول الحال"), Grade::Majhul);
        assert_eq!(grade("مجهول"), Grade::Majhul);
    }

    #[test]
    fn red_rank_8_and_a_weak_memory() {
        assert_eq!(grade("ضعيف"), Grade::Weak);
        assert_eq!(grade("ضعيف الحفظ"), Grade::Weak);
        assert_eq!(
            (rank("صدوق ، ضعيف الحفظ"), grade("صدوق ، ضعيف الحفظ")),
            (Some(5), Grade::Weak)
        );
    }

    #[test]
    fn red_jiddan_on_a_fault_of_precision() {
        assert_eq!(
            (rank("صدوق ، سيئ الحفظ جدا"), grade("صدوق ، سيئ الحفظ جدا")),
            (Some(5), Grade::Weak)
        );
    }

    #[test]
    fn red_reports_that_cannot_be_told_apart_or_left_for_a_mixing_up() {
        // ليث بن أبي سليم (5347), رواد بن الجراح (2026: also «ضعف شديد», without an integrity problem)
        assert_eq!(grade("صدوق اختلط جدا ، ولم يتميز حديثه فترك"), Grade::Weak);
        assert_eq!(
            grade("صدوق ، اختلط بآخره فترك ، وفي حديثه عن الثوري ضعف شديد"),
            Grade::Weak
        );
        // سفيان بن وكيع (2482): his scribe's insertions, which he would not drop
        assert_eq!(
            grade(
                "كان صدوقا ، إلا أنه ابتلي بوراقه فأدخل عليه ما ليس من حديثه فنصح فلم يقبل فسقط حديثه"
            ),
            Grade::Weak
        );
    }

    #[test]
    fn red_rank_10_left_for_precision_only() {
        let text = "متروك ، احترقت كتبه فحدث من حفظه فاشتد غلطه ، وكان عارفا بالأنساب";
        assert_eq!((rank(text), grade(text)), (Some(10), Grade::Weak));
    }

    #[test]
    fn red_stealing_hadith_is_no_accusation_of_lying() {
        // يحيى بن عبد الحميد الحماني (6946): no rank, the colour red
        let v = verdict(Some("حافظ ، إلا أنهم اتهموه بسرقة الحديث"), None, None);
        assert_eq!((v.rank, v.grade), (None, Grade::Weak));
    }

    #[test]
    fn black_rank_10_with_no_reason_of_precision() {
        for text in [
            "متروك",
            "متروك الحديث",
            "منكر الحديث",
            "تركوه ، وكذبه ابن معين",
            "ضعيف جدا",
        ] {
            assert_eq!(
                (rank(text), grade(text)),
                (Some(10), Grade::Rejected),
                "{text}"
            );
        }
        // a precision fault beside a charge of lying stays black
        assert_eq!(
            grade("متروك مع معرفته ، لأنه كان يتلقن ، وقد أطلق عليه ابن معين : الكذب"),
            Grade::Rejected
        );
    }

    #[test]
    fn black_ranks_11_and_12() {
        assert_eq!(
            (rank("متهم بالكذب"), grade("متهم بالكذب")),
            (Some(11), Grade::Rejected)
        );
        assert_eq!(rank("متروك رماه أحمد بالكذب"), Some(11));
        assert_eq!((rank("كذاب"), grade("كذاب")), (Some(12), Grade::Rejected));
    }

    #[test]
    fn a_bare_ittahamuhu_is_no_rank_11() {
        // فائد بن عبد الرحمن (5057): متروك, rank 10, black
        let v = verdict(Some("متروك اتهموه"), None, None);
        assert_eq!((v.rank, v.grade), (Some(10), Grade::Rejected));
    }

    // The narrators decided by name, with their Taqrib words.

    fn named(id: i64, text: &str) -> Grade {
        verdict_for(id, Some(text), None, None).grade
    }

    #[test]
    fn decided_by_name_green() {
        assert_eq!(
            named(4316, "ثقة حافظ شهير ، وله أوهام . وقيل : كان لا يحفظ القرآن"),
            Grade::Thiqa
        );
        assert_eq!(named(11, "وثقه الأئمة"), Grade::Thiqa);
    }

    #[test]
    fn decided_by_name_orange() {
        let harith = "وثقه الجمهور ، وفي أحاديثه مناكير ضعفه بسببها الأزدي وابن حبان وغيرهما ، فلعله تغير حفظه في الآخر";
        assert_eq!(rank(harith), Some(5));
        assert_eq!(named(1236, harith), Grade::Lesser);
        assert_eq!(named(4387, "صدوق يهم كثيرا ، ويرسل ، ويدلس"), Grade::Lesser);
        assert_eq!(named(7091, "صدوق يخطئ كثيرا ، وكان يدلس ."), Grade::Lesser);
        assert_eq!(
            named(
                2777,
                "صدوق يخطئ كثيرا , تغير حفظه منذ ولي القضاء بالكوفة ، وكان عادلا فاضلا عابدا شديدا على أهل البدع"
            ),
            Grade::Lesser
        );
        assert_eq!(
            named(64, "صدوق، له مناكير ، قيل : إنها من قبل الراوي عنه"),
            Grade::Lesser
        );
        assert_eq!(
            named(3680, "زاهد ، صدوق ، روى مناكير كثيرة يتفرد بها"),
            Grade::Lesser
        );
    }

    #[test]
    fn decided_by_name_red() {
        for (id, text) in [
            (5717, "صدوق ، سيئ الحفظ جدا"),
            (
                3868,
                "صدوق ، خلط بعد احتراق كتبه ، ورواية ابن المبارك وابن وهب عنه أعدل من غيرهما",
            ),
            (4406, "صدوق يخطئ كثيرا ، وكان شيعيا مدلسا"),
            (5347, "صدوق اختلط جدا ، ولم يتميز حديثه فترك"),
            (5526, "صدوق ذهبت كتبه فساء حفظه ، وخلط كثيرا وعمي فصار يلقن"),
            (1309, "صدوق كثير الخطأ والتدليس"),
            (5203, "صدوق له مناكير"),
            (
                2026,
                "صدوق ، اختلط بآخره فترك ، وفي حديثه عن الثوري ضعف شديد",
            ),
            (654, "صدوق سيء الحفظ ، نسب إلى الغلو في التشيع"),
            (6946, "حافظ ، إلا أنهم اتهموه بسرقة الحديث"),
        ] {
            assert_eq!(named(id, text), Grade::Weak, "{id}");
        }
        // the rank stays his
        assert_eq!(
            verdict_for(5203, Some("صدوق له مناكير"), None, None).rank,
            Some(5)
        );
    }

    #[test]
    fn decided_by_name_yellow_a_charge_ibn_hajar_rejects() {
        // يحيى بن أكثم (6890)
        assert_eq!(
            named(
                6890,
                "فقيه صدوق ، إلا أنه رمي بسرقة الحديث  ولم يقع ذلك له ، وإنما كان يرى الرواية   بالإجازة والوجادة"
            ),
            Grade::Saduq
        );
    }

    #[test]
    fn decided_by_name_black() {
        assert_eq!(named(5057, "متروك اتهموه"), Grade::Rejected);
    }

    #[test]
    fn the_weak_list_makes_red_only_a_saduq() {
        // in the list: yellow by his words (عبد الله بن بديل, 3579), red by Ibn Hajar's «وهو ضعيف»
        assert_eq!(grade("صدوق يخطئ"), Grade::Saduq);
        assert_eq!(named(3579, "صدوق يخطئ"), Grade::Weak);
        // never lighter, nor another colour than a saduq's
        assert_eq!(named(3579, "متروك"), Grade::Rejected);
        assert_eq!(named(3579, "ثقة"), Grade::Thiqa);
        // not in the list
        assert_eq!(named(1, "صدوق يخطئ"), Grade::Saduq);
    }

    /// A verdict's grade and rank.
    type GradeRank = (Grade, Option<u8>);

    /// The decisions by id: each narrator's Taqrib words, what they give by themselves
    /// (`verdict_by_lists`) and what was decided (`verdict_for`), as (grade, rank).
    const DECIDED: [(i64, &str, GradeRank, GradeRank); 17] = [
        (
            1827,
            "صدوق ، ربما خالف",
            (Grade::Lesser, Some(5)),
            (Grade::Saduq, Some(5)),
        ),
        (
            2725,
            "صدوق ، ربما خالف",
            (Grade::Lesser, Some(5)),
            (Grade::Saduq, Some(5)),
        ),
        (
            2872,
            "صدوق ، ربما خالف",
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
            "صدوق ، ربما خالف",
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
            "صدوق ، أكثر الرواية عن الضعفاء والمجاهيل فضعف بسبب ذلك حتى نسبه ابن نمير إلى الكذب . وقد وثقه ابن معين",
            (Grade::Lesser, Some(5)),
            (Grade::Saduq, Some(5)),
        ),
        (
            1227,
            "كذبه الشعبي في رأيه ورمي بالرفض ، وفي حديثه ضعف",
            (Grade::Rejected, Some(12)),
            (Grade::Weak, Some(8)),
        ),
        (
            6975,
            "ضعيف ، ويقال : إن حماد بن زيد كذبه .",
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
            "متروك الحديث عن الزهري ، لين في غيره",
            (Grade::Rejected, Some(10)),
            (Grade::Weak, Some(10)),
        ),
        (
            3458,
            "ضعفه أحمد ، وقال ابن معين : لا بأس به",
            (Grade::Saduq, Some(5)),
            (Grade::Lesser, Some(6)),
        ),
        (
            10967,
            "ضعفه أبو زرعة ، ومشاه أحمد .",
            (Grade::Weak, Some(8)),
            (Grade::Lesser, Some(6)),
        ),
        (
            3662,
            "متروك ، اتهمه بالكذب أبو داود وغيره",
            (Grade::Rejected, Some(10)),
            (Grade::Rejected, Some(11)),
        ),
        (
            2837,
            "وثقه ابن معين والنسائي ، وأغرب ابن عبد البر فقال : لا يحتج به",
            (Grade::Weak, Some(8)),
            (Grade::None, None),
        ),
    ];

    #[test]
    fn the_decisions_by_id_replace_the_grade_and_rank_of_their_words() {
        for (id, text, before, after) in DECIDED {
            let was = verdict_by_lists(id, Some(text), None, None);
            assert_eq!((was.grade, was.rank), before, "{id} before");
            let is = verdict_for(id, Some(text), None, None);
            assert_eq!((is.grade, is.rank), after, "{id} decided");
            // whose words it was read from stays
            assert_eq!((is.by, is.from), (was.by, was.from), "{id}");
        }
    }

    #[test]
    fn the_decisions_by_id_are_these_seventeen_narrators_only() {
        let table: Vec<_> = DECIDED_BY_ID
            .iter()
            .map(|&(id, g, r)| (id, (g, r)))
            .collect();
        let tested: Vec<_> = DECIDED
            .iter()
            .map(|&(id, _, _, after)| (id, after))
            .collect();
        assert_eq!(table, tested);
        // the same words without the decision keep their grade: they are no rule
        assert_eq!(named(1, "صدوق ربما خالف"), Grade::Lesser);
        assert_eq!(named(1, "ضعيف جدا"), Grade::Rejected);
        assert_eq!(
            verdict_for(1, Some("متروك ، اتهمه بالكذب أبو داود وغيره"), None, None).rank,
            Some(10)
        );
        // جويبر بن سعيد stays black: Ibn Hajar calls him «متروك»
        assert_eq!(decided_by_id(1190), None);
        assert_eq!(named(1190, "ضعيف جدا"), Grade::Rejected);
    }

    #[test]
    fn salih_ibn_abi_maryam_has_the_grade_of_his_words_without_the_odd_weakening() {
        // 2837: «وأغرب ابن عبد البر فقال: لا يحتج به» taken out, the rest is another critic's word, no rank
        assert_eq!(
            verdict(Some("وثقه ابن معين والنسائي"), None, None),
            Verdict::UNRANKED
        );
        assert_eq!(
            verdict_for(
                2837,
                Some("وثقه ابن معين والنسائي ، وأغرب ابن عبد البر فقال : لا يحتج به"),
                None,
                None
            ),
            Verdict::UNRANKED
        );
    }

    #[test]
    fn bad_memory_without_saduq_is_light_weakness() {
        assert_eq!(rank("سيء الحفظ"), Some(6));
        assert_eq!(rank("صدوق سيء الحفظ"), Some(5));
        assert_eq!(rank("ضعيف الحفظ"), Some(8));
    }

    #[test]
    fn a_negation_is_not_the_word_it_negates() {
        assert_eq!(grade("ليس بثقة"), Grade::Weak);
        // عكرمة مولى ابن عباس (4458): a charge of lying Ibn Hajar rejects is no rank 12
        let v = verdict(
            Some("ثقة ثبت عالم بالتفسير ، لم يثبت تكذيبه عن ابن عمر ، ولا تثبت عنه بدعة"),
            None,
            None,
        );
        assert_eq!((v.rank, v.grade), (Some(2), Grade::Thiqa));
        assert_eq!(rank("كذبه أحمد"), Some(12));
    }

    #[test]
    fn al_dhahabi_only_where_ibn_hajar_is_silent() {
        let v = verdict(None, Some("ثقة"), None);
        assert_eq!((v.grade, v.by), (Grade::Thiqa, Some(Critic::Dhahabi)));
        let v = verdict(Some("ضعيف"), Some("ثقة"), None);
        assert_eq!((v.grade, v.by), (Grade::Weak, Some(Critic::IbnHajar)));
        // Ibn Hajar's words with no grade are his: al-Dhahabi does not stand in for them
        assert_eq!(
            verdict(Some("وثقه النسائي"), Some("ثقة"), None).grade,
            Grade::None
        );
    }

    #[test]
    fn a_companion_by_the_tabaqa() {
        assert_eq!(verdict(None, None, Some("صحابي")).grade, Grade::Companion);
        assert_eq!(
            verdict(Some("أمير المؤمنين مشهور جم المناقب"), None, Some("صحابي")).grade,
            Grade::Companion
        );
        assert_eq!(
            verdict(Some("مختلف في صحبته"), None, Some("صحابي")).grade,
            Grade::CompanionDisputed
        );
        assert_eq!(verdict(None, None, None), Verdict::NONE);
    }

    #[test]
    fn no_rank_in_the_taqrib_is_not_the_same_as_no_entry_in_it() {
        // his entry quotes another critic, or has his tabaqa only: he is in the Taqrib, without a rank
        assert_eq!(verdict(Some("وثقه العجلي"), None, None), Verdict::UNRANKED);
        assert_eq!(verdict(None, None, Some("الثالثة")), Verdict::UNRANKED);
        assert_eq!(
            verdict(None, Some("روى عنه فلان"), Some("الثالثة")),
            Verdict::UNRANKED
        );
        // no entry, and al-Dhahabi's words give no grade: not in the Taqrib
        assert_eq!(verdict(None, Some("روى عنه فلان"), None), Verdict::NONE);
        assert_eq!(verdict(Some("  "), None, Some(" ")), Verdict::NONE);
        // al-Dhahabi stands in for an entry that has his tabaqa only
        let v = verdict(None, Some("ثقة"), Some("الثالثة"));
        assert_eq!((v.grade, v.by), (Grade::Thiqa, Some(Critic::Dhahabi)));
    }

    #[test]
    fn an_entry_is_read_up_to_where_the_critic_quotes_another_or_lists_the_chains() {
        // Lisan al-Mizan, as the data has them
        assert_eq!(
            entry_grade(
                "3580 - سليمان بن أحمد بن أيوب اللخمي الطبراني ، الحافظ الثبت المعمر ، أبو القاسم ، لا ينكر له التفرد في سعة ما روى . لينه الحافظ أبو بكر بن مردويه"
            ),
            Grade::Thiqa
        );
        assert_eq!(
            entry_grade(
                "690 - أحمد بن عمرو بن عبد الخالق العتكي الحافظ أبو بكر البزار : صاحب المسند الكبير صدوق مشهور . قال أبو أحمد الحاكم : يخطئ"
            ),
            Grade::Saduq
        );
        // «أحاديث ساقطة» after «ولكنه» is the Mustadrak's, not the man's
        assert_eq!(
            entry_grade(
                "7020 - محمد بن عبد الله الضبي النيسابوري الحاكم ، أبو عبد الله الحافظ ، صاحب التصانيف . إمام صدوق ، ولكنه يصحح في مستدركه أحاديث ساقطة"
            ),
            Grade::Saduq
        );
        assert_eq!(
            entry_grade(
                "771 - ز - أحمد بن محمد بن سلامة الطحاوي : ولد بطحا قرية من صعيد مصر . قاله أبو سعيد بن يونس"
            ),
            Grade::None
        );
        // the Siyar; a teacher's title after «سمع» is not his
        assert_eq!(
            entry_grade("15 - الطحاوي الإمام العلامة الحافظ الكبير ، محدث الديار المصرية"),
            Grade::Thiqa
        );
        assert_eq!(
            entry_grade("فلان بن فلان . سمع من الحافظ السلفي"),
            Grade::None
        );
        assert_eq!(entry_grade("فلان بن فلان ، ضعيف . قال ابن معين"), Grade::Weak);
    }
}
