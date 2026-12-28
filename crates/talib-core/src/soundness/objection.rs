//! Whether a judgment has words of criticism, for the warning «في بعضها نقد» beside the sayings the line of soundness
//! only counts. Looser than [`super::verdict`], on purpose: what is shown as a scholar's ruling must be one beyond doubt,
//! while an objection left out makes a favourable ruling read as agreed. So any word of weakness, of a fault in the
//! chain, of a mistake or of a better route is enough, whoever or whatever it is said of, unless a «لا» or «ليس» goes
//! right before it («ليس فيه اضطراب»).

use std::sync::LazyLock;

use regex::Regex;

use super::wording::folded_words;

struct Signs {
    /// «لا يعرف إلا من حديث إسرائيل»: a «لا» that an «إلا» undoes
    but: Regex,
    /// a word of criticism, with the word of denial before it, if any
    word: Regex,
    /// a word of soundness denied, and what faults a chain
    denied: Regex,
    /// a word on which route is right, when it is the one that stops before the Prophet or leaves his companion out; and
    /// «مرسل», but not «رواه فلان مرسلا», which only tells of a route
    lower: Regex,
}

static SIGNS: LazyLock<Signs> = LazyLock::new(|| {
    let re = |s: &str| Regex::new(s).expect("a rule");
    // a word with what it takes before and after it
    let end = "(?:ا|ه|ها|هما|هم|وا|وه|وهما|ون|ين|ان|تان|تين|ات|ته|ت|اء)?";
    let bad = "ضعيف|ضعف|ضعاف|تضعيف|يضعف|اضعف|مضعف|منكر|مناكير|نكاره|ينكر|انكر|استنكر|مستنكر|باطل|بطلان|موضوع|مكذوب|كذاب|كذب|يكذب\
               |شاذ|شذوذ|معلول|معل|معلل|اعلال|تعليل|واه|واهي|وهن|توهين|لين|متروك|ترك|مضطرب|اضطراب|اضطرب|يضطرب|منقطع|انقطاع|معضل\
               |اعضل|مجهول|جهاله|جهالت|مجاهيل|يجهل|مقال|خطا|اخطا|يخطي|مخطي|غلط|يغلط|مدلس|تدليس|يدلس|دلس|عنعن|اختلط|اختلاط|خلط|مخلط\
               |ساقط|طعن|متهم|اتهم|مقلوب|مدرج|تصحيف|توهيم|اوهام";
    let whole = "اعله|علته|عله|شذ|جهله|الوهم|ووهم|فوهم|وهما|وهمين|يهم|خولف|ضعفاء|الوضع|بالوضع|يضع الحديث|سي(?:ء|ي) الحفظ|كان ينكر\
                 |تكلم(?:وا)? فيه|تكلم (?:[ء-ي]+ ){1,4}في|متكلم فيه|مختلف فيه|مختلف في الاحتجاج|في(?:ه|هما|هم) كلام|فيه نظر|في (?:[ء-ي]+ ){0,6}نظر";
    let no = "(?:[وف]?(?:لا|ليس|ليست|لم|ما|غير|بلا|بغير|دون|يسلم من|سلم من) (?:(?:فيه|له|به|اعلم|نعلم|اعرف|هو|هذا|في) ){0,3})";
    let lower = "(?:ال|ب|بال)?(?:مرسل|موقوف|وقف|ارسال|مقطوع)(?:ا|ه)?";
    let right = "(?:صواب|اصح|اشبه|محفوظ|صحيح|صحح|رجح|راجح|صوب|ترجيح|اقوي|اولي)";
    Signs {
        but: re("(?:لا|لم|ما) (?:يعرف|اعرف|يسمع|نسمع|اسمع)(?:ه|ها)?(?: [ء-ي]+){0,3} الا(?: |$)"),
        word: re(&format!(
            "(?:^| )(?P<no>{no})?(?:[وف]?(?:ال|ب|بال|ل|لل)?(?:{bad}){end}|[وف]?(?:{whole}))(?: |$)"
        )),
        denied: re(concat!(
            r"(?:^| )(?:[وف]?(?:لا|لم|ما|غير|لست|ولست) (?:يصح|يصحح|تصح|يثبت|تثبت|يثبتها|ثابت|صحيح|صح|ثبت|محفوظ|قوي|يحتج|يجوز (?:ان يحتج|الاحتجاج)",
            r"|حجه|يتابع|متصل|معروف|يسمع|نسمع|يدرك|يلق|يلقي|سمع|اصل|ثقه|تقوم|يقوم|اعرف|يعرف|يسم|يسمي",
            r"|(?:اجد|ار) من (?:ترجم|ذكر|وثق)|اقف له|يكن (?:حافظ|بالحافظ|بالقوي))(?:ا|ه|ها|هما|هم|وا|وه|ون|ان)?",
            // «لا أعرف ليزيد سماعا من سلمة»
            r"|[وف]?(?:لا|لم) (?:اعرف|نعرف|يعرف|نعلم|اعلم) (?:[ء-ي]+ ){1,4}سماعا?",
            r"|[وف]?ليس(?:ت)? (?:[ء-ي]+ ){0,5}(?:ب(?:ال)?(?:صحيح|ثابت|قوي|شيء|شي|ذاك|ذلك|قايم|محفوظ|حجه|متين|معروف|ثقه|متصل|حافظ)ه?",
            r"|يصح|يثبته?|محفوظا|صحيحا|له اصل))(?: |$)",
        )),
        lower: re(&format!(
            "{right}(?:ا|ه|وا|ان)?(?: [ء-ي]+){{0,16}} [وف]?{lower}(?: |$)|(?:^| )[وف]?{lower}(?: [ء-ي]+){{0,5}} [وف]?(?:ال|ب|بال)?{right}(?: |$)\
             |(?:^| )[وف]?(?:مرسل|مرسله)(?: |$)|^[وف]?(?:ال)?مرسلا?(?: [ء-ي]+){{0,3}}$"
        )),
    }
});

/// Words in favour of a hadith, its chain or a man in it.
static FAVOUR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        "(?:^| )[وف]?(?:ال|ب|بال)?(?:صحيح|صححه|صححوه|حسن|حسنه|حسنوه|جيد|ثقه|ثقات|وثق|وثقه|وثقوه|موثقون|موثوقون|صدوق|قوي|ثابت|باس)(?: |$)",
    )
    .expect("a rule")
});

/// Whether a judgment is criticism and has no word in favour, for «كلها نقد»: that all are is said only when beyond
/// doubt, and «ضعيف وبقية رجاله ثقات» or «والصحيح المرسل» leaves «في بعضها نقد», which holds too.
#[must_use]
pub fn only_objects(text: &str) -> bool {
    let folded = folded_words(text).join(" ");
    objects(text) && !FAVOUR.is_match(&SIGNS.denied.replace_all(&folded, " "))
}

/// «وهم» is "a mistake" as often as "and they": these after it make it "they".
const THEY: [&str; 9] = [
    "ثقات",
    "اثبات",
    "حفاظ",
    "اعلم",
    "اصحاب",
    "رجال",
    "جماعه",
    "كلهم",
    "دخل",
];

/// Whether a judgment has words of criticism: see the module.
#[must_use]
pub fn objects(text: &str) -> bool {
    let words = folded_words(text);
    // the book of ابن القطان is no mistake
    let signs = &*SIGNS;
    let s = words.join(" ").replace("الوهم والايهام", "");
    let s = signs.but.replace_all(&s, "الا ");
    // the searches go on from the space that ends a match: it begins the next word
    let mut from = 0;
    while let Some(m) = s.get(from..).and_then(|rest| signs.word.captures(rest)) {
        if m.name("no").is_none() {
            return true;
        }
        from += m.get(0).map_or(1, |m| m.end().saturating_sub(1).max(1));
    }
    signs.denied.is_match(&s)
        || signs.lower.is_match(&s)
        || words.iter().enumerate().any(|(i, w)| {
            w == "وهم"
                && words
                    .get(i + 1)
                    .is_none_or(|next| !THEY.contains(&next.as_str()))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn criticism_with_a_word_in_favour_is_not_only_that() {
        // the sayings on ابن ماجه 2018
        for text in [
            "المرسل أشبه",
            "رجح المرسل",
            "ضعفه بعبيد الله بن الوليد الوصافي وهو ضعيف",
            "ليس هذا الحديث بصحيح",
            "ولا يصح",
        ] {
            assert!(only_objects(text), "{text}");
        }
        for text in [
            "وفيه ابن لهيعة وهو ضعيف وبقية رجاله ثقات",
            "والصحيح المرسل",
            "صححه الحاكم وضعفه غيره",
            "حديث حسن",
        ] {
            assert!(!only_objects(text), "{text}");
        }
    }

    #[test]
    fn an_objection_is_seen_whatever_it_is_said_of() {
        for text in [
            // hidden behind a favourable ruling: الحاكم 52507, 54350, 55052, الترمذي 98454
            "منكر",
            "ولا يثبت رفع هذا الحديث",
            "هو مع ضعف إسناده منكر مخالف للصحيح",
            "لا يثبته أهل النقل وفي إسناده مقال",
            "ضعفه بأن ميمون بن أبي شبيب لم يدرك عليا",
            "وضَعَّفَهُ",
            "فيه ابن لهيعة وهو ضعيف",
            "ليس بالقوي",
            "ليس هذا الحديث بصحيح",
            "لا أصل له",
            "أعله ابن القطان بالانقطاع",
            "في إسناده نظر",
            "فيه نظر",
            "المرسل أصح",
            "والصواب عن الزهري عن سعيد مرسلا",
            "وهذا حديث مرسل",
            "وقفه أشبه بالصواب",
            "ووهم فيه على الزهري",
            "وهذا وهم",
            "لم يسمع من أبيه وبقية رجاله ثقات",
            "ليس فيه اضطراب لكنه منقطع",
            "وفيه حيان بن حجر ولم أعرفه وبقية رجاله ثقات",
            "وفيه من لم يسم",
            "غريب وفي سنده سعيد بن زرعة مختلف فيه",
            "وفيه عبد الرحمن بن زيد بن أسلم وفيه كلام",
            "لا أعرف ليزيد بن خصيفة سماعا من سلمة",
            "وقال أبو حاتم إنه مرسل يعني بين إبراهيم وأبيه",
            "وكلها غير محفوظة",
            "وفيه من يجهل",
            "وقد تكلم بعض أهل العلم في أبي معشر من قبل حفظه",
            "حديث سلمة بن محمد عن جده عمار مرسل",
            "كذبه أبو زرعة وغيره",
            "عامة ما يرويه عن الضعفاء",
            "وصحح أبو حاتم إرساله",
            "لا يصح إلا موقوفا",
            "في سماع طاوس من عثمان نظر",
            "ليست هذه اللفظة بمحفوظة",
            "اضطربوا فيه",
            "فيه عمرو بن محمد العقيلي وهو متروك",
        ] {
            assert!(objects(text), "{text}");
        }
    }

    #[test]
    fn what_has_no_criticism_or_denies_it_is_not_an_objection() {
        for text in [
            "",
            "صحيح على شرط الشيخين",
            "رجاله رجال الصحيح",
            "رجاله ثقات",
            "والصحيح عن معتمر عن عبد الله",
            "ليس فيه اضطراب بل هي رواية راجحة",
            "لا أعلم له علة",
            "إسناده غير منقطع",
            "ولم يضعفه",
            "لا مطعن لأحد فيه",
            "ذكره ابن القطان في الوهم والإيهام",
            "حديث غريب حسن لا يعرف إلا من حديث إسرائيل",
            "أخرجه عن وكيع به فذكره مرسلا",
            "لا يختلف أهل العلم بالحديث في ثبوته",
            "حسن غريب ولم نعرف هذا الحديث إلا من هذا الوجه",
            "وهم ثقات",
            "الأسانيد متواترة به وهي صحاح",
            "حسن غريب لا نعرفه إلا من هذا الوجه",
            "لعله محفوظ",
            "يرويه شعبة واختلف عنه",
        ] {
            assert!(!objects(text), "{text}");
        }
    }
}
