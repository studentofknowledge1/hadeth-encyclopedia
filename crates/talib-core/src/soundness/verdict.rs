//! Which of the scholars' judgments are a verdict on a hadith's text or its chain, in words a layman reads rightly.
//!
//! The data ties 75,439 judgments to the hadiths, and most say something else: which route is right («والصحيح عن معتمر
//! عن عبد الله», which reads as "it is sound" and is not), whether a companion's words were raised («الموقوف أصح»), what
//! a narrator is worth («فيه ابن لهيعة وهو ضعيف»), that a chain's men are trustworthy («رجاله رجال الصحيح», in which a
//! layman sees «الصحيح»), or that a scholar was silent. So the rule is not a search for «صحيح»: the **whole** judgment
//! must be made of known words of a verdict, and one word more, whatever it is, leaves it out. Those left out stay
//! where they are, among the hadith's judgments («الحكم على الحديث»).

use std::sync::LazyLock;

use regex::Regex;

use super::wording::folded_words;

/// Which way a verdict goes. Never said to the reader: it only keeps a favourable one from being shown alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stand {
    For,
    Against,
    /// «غريب» alone
    Neither,
}

/// A judgment that is a verdict.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Verdict {
    pub stand: Stand,
    /// It speaks of the chain («إسناده صحيح») and not of the hadith.
    pub on_chain: bool,
}

/// The most words of a verdict: the longest that is only that («حسن غريب لا نعرفه إلا من حديث …»).
const MOST_WORDS: usize = 30;

/// The words that make a verdict, folded as [`folded_words`] folds.
struct Rules {
    /// on the hadith
    text: Regex,
    /// on its chain
    chain: Regex,
    /// a scholar's deed: «صححه», «ضعفه»
    deed: Regex,
    /// what is said after «حديث ابن عمر» in the compiler's own words after his text
    after_name: Regex,
    against: Regex,
    in_favour: Regex,
    /// what a verdict is of
    named: Regex,
}

static RULES: LazyLock<Rules> = LazyLock::new(|| {
    let grade = "(?:صحيح|حسن|ضعيف|منكر|باطل|موضوع|غريب|جيد|قوي|ثابت|شاذ|معلول|واه|لين|صالح)";
    let no = "(?:ليس بصحيح|ليس بثابت|ليس بالقوي|ليس بقوي|ليس بالقايم|ليس بذاك|ليس بشيء|لا يصح|لا يثبت|لم يصح|لم يثبت\
              |غير صحيح|غير ثابت|غير قوي|لا اصل له|لا باس به)";
    let is = format!("(?:{grade}(?: و?{grade})*(?: جدا)?|{no})");
    let hadith = "(?:حديث|الحديث|خبر|الخبر|اثر|الاثر)";
    let chain = "(?:اسناد|الاسناد|سند|السند|اسناده|سنده)";
    let terms = "(?:و?علي شرط (?:الشيخين|مسلم|البخاري|البخاري ومسلم|مسلم والبخاري)|و?علي شرطهما)";
    let not_theirs = "(?:ولم يخرجاه|ولم يخرجه|ولم يخرجوه)(?: (?:بهذه السياقه|بهذا السياق|بهذا اللفظ|بهذه الزياده|بهذا الاسناد\
                      |بطوله|هكذا))?";
    // the men of the chain: only after a verdict, never one by themselves
    let men = "و?(?:رجاله|رواته|رجال اسناده)(?: كلهم)? (?:ثقات|موثقون|وثقوا|رجال الصحيح|رجال الصحيحين|رجال الشيخين|رجال مسلم\
               |رجال البخاري|ثقات رجال الصحيح)(?: (?:غير|خلا|ما خلا|سوي) (?:[ء-ي]+ ){1,7}وهو ثقه)?";
    let way = "(?:من هذا الوجه|بهذا الاسناد|بهذا اللفظ|بهذا السياق)";
    let only =
        format!("(?:و?لا (?:نعرفه|اعرفه)(?: مرفوعا)? الا (?:{way}|من حديث(?: [ء-ي]+){{1,8}}))");
    let t = format!("(?: (?:{terms}|{not_theirs}|{way}|{only}|{men}))*");
    let this = "(?:(?:هذا|هو|ان هذا) )?";
    let scholar = "(?:الترمذي|الحاكم|ابن حبان|ابن خزيمه|البيهقي|الدارقطني|النووي|الذهبي|ابن القطان|ابن حجر|المنذري|ابن عبد البر\
                   |البخاري|مسلم|احمد|النسايي|ابو حاتم|ابو زرعه|ابن السكن|ابن حزم|الطحاوي|العقيلي|ابن عدي|ابن الجوزي|البغوي\
                   |الضياء|ابن المنذر|ابو داود|الطبري|ابو عوانه|البوصيري|عبد الحق|ابن الملقن|ابن معين|يحيي بن معين|السيوطي)";
    let deed = "(?:صححه|حسنه|ضعفه|قواه|(?:صحح|حسن|ضعف|جود) (?:اسناده|سنده)|(?:صحح|حسن|ضعف) (?:هذا )?الحديث)";
    let rule = |of: &[String]| Regex::new(&format!("^(?:{})$", of.join("|"))).expect("a rule");
    Rules {
        text: rule(&[
            // «هذا صحيح» alone points at a route or a saying before it
            format!("و?(?:{this}{hadith} )?{is}{t}"),
            format!("و?(?:هذا|هو) (?:{is}) (?:{terms}|{not_theirs}|{way}|{only}){t}"),
            "و?(?:هذا|هو) (?:ضعيف|منكر|باطل|موضوع)(?: جدا)?".to_owned(),
            format!("و?(?:{this}{hadith} )?{terms}{t}"),
            format!("و?{no} هذا(?: الحديث)?"),
            format!("و?{this}{hadith} (?:مضطرب|غير محفوظ|ليس بمحفوظ)"),
        ]),
        chain: rule(&[
            format!("و?{this}(?:{hadith} )?{chain} (?:{is}|{terms}|فيه ضعف|فيه مقال|منقطع|مجهول|مضطرب){t}"),
            format!("و?{this}(?:{hadith} )?(?:صحيح|حسن|ضعيف|جيد|قوي) (?:الاسناد|السند){t}"),
            format!("و?ب(?:اسناد|سند) {is}{t}"),
            "و?في (?:اسناده|سنده|هذا الاسناد) (?:ضعف|مقال|نظر|انقطاع|اضطراب|لين)".to_owned(),
        ]),
        deed: rule(&[format!("و?{deed}(?: {scholar}(?: و{scholar})*)?")]),
        after_name: rule(&[format!("{is}{t}")]),
        against: Regex::new(
            "ضعيف|ضعف|منكر|باطل|موضوع|شاذ|معلول|(?:^| )واه|لين|ليس ب|لا يصح|لا يثبت|لم يصح|لم يثبت|غير (?:صحيح|ثابت|قوي|محفوظ)\
             |لا اصل|منقطع|مجهول|مضطرب|مقال|نظر|انقطاع|اضطراب",
        )
        .expect("a rule"),
        in_favour: Regex::new("صحيح|حسن|جيد|قوي|ثابت|صالح|صحح|جود|قواه|لا باس|شرط").expect("a rule"),
        named: Regex::new("حديث|خبر|اثر|اسناد|سند").expect("a rule"),
    }
});

/// The verdict a judgment is, or none: see the module. `own` for a compiler's words after his own text in his book,
/// where «حديث ابن عمر حديث حسن صحيح» can only be of the hadith before it.
#[must_use]
pub fn verdict(text: &str, own: bool) -> Option<Verdict> {
    let words = folded_words(text);
    if words.is_empty() || words.len() > MOST_WORDS {
        return None;
    }
    let s = words.join(" ");
    // «غريب بهذا اللفظ» in another's book is of the words he quotes there, which may not be this text's
    if !own && s.contains("بهذا اللفظ") {
        return None;
    }
    let r = &*RULES;
    let on_chain = if r.text.is_match(&s) || r.deed.is_match(&s) || (own && is_named(&words)) {
        false
    } else if r.chain.is_match(&s) {
        true
    } else {
        return None;
    };
    let stand = if r.against.is_match(&s) {
        Stand::Against
    } else if r.in_favour.is_match(&s) {
        Stand::For
    } else {
        Stand::Neither
    };
    // a bare «ضعفه» or «لا يصح» in another's book is often of another saying there, or of one route: 9 of 38 read
    if !own && stand == Stand::Against && !r.named.is_match(&s) {
        return None;
    }
    Some(Verdict { stand, on_chain })
}

/// «حديث ابن عمر حديث حسن صحيح»: a name of one to seven words, then the verdict.
fn is_named(words: &[String]) -> bool {
    /// not a name: it compares, or says no
    const NOT_NAMES: [&str; 7] = ["اصح", "ليس", "لا", "غير", "وحديث", "احسن", "اشبه"];
    if !matches!(words[0].as_str(), "حديث" | "وحديث") {
        return false;
    }
    let Some(at) =
        (2..words.len().min(9)).find(|&i| matches!(words[i].as_str(), "حديث" | "الحديث"))
    else {
        return false;
    };
    !words[1..at].iter().any(|w| NOT_NAMES.contains(&w.as_str()))
        && RULES.after_name.is_match(&words[at + 1..].join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stand(text: &str) -> Option<Stand> {
        verdict(text, false).map(|v| v.stand)
    }

    #[test]
    fn a_verdict_on_the_hadith_or_its_chain_is_one() {
        for (text, on_chain) in [
            ("هَذَا حَدِيثٌ صَحِيحٌ عَلَى شَرْطِ الشَّيْخَيْنِ ، وَلَمْ يُخَرِّجَاهُ", false),
            ("هَذَا حَدِيثٌ حَسَنٌ ، غَرِيبٌ مِنْ هَذَا الْوَجْهِ.", false),
            ("حسن غريب لا نعرفه إلا من حديث حماد بن سلمة", false),
            ("صححه", false),
            ("صحح إسناده الحاكم", false),
            ("هو صحيح على شرط الشيخين", false),
            ("صحيح الإسناد ولم يخرجاه", true),
            ("إسناده صحيح، رجاله ثقات", true),
            ("وإسناده جيد", true),
        ] {
            let expected = Verdict {
                stand: Stand::For,
                on_chain,
            };
            assert_eq!(verdict(text, false), Some(expected), "{text}");
        }
        assert_eq!(stand("غريب"), Some(Stand::Neither));
        assert_eq!(
            stand("هذا حديث غريب لا نعرفه إلا من هذا الوجه"),
            Some(Stand::Neither)
        );
    }

    #[test]
    fn a_no_is_against_and_never_read_as_its_word() {
        for text in [
            "لا يصح هذا الحديث",
            "هذا حديث غير ثابت",
            "ضعف هذا الحديث البخاري",
            "إسناده ليس بالقوي",
            "حديث منكر",
            "في إسناده مقال",
            "هذا حديث لا أصل له",
        ] {
            assert_eq!(stand(text), Some(Stand::Against), "{text}");
        }
    }

    #[test]
    fn a_bare_word_against_is_a_verdict_in_its_sayers_own_book_only() {
        // يحيى القطان «ضعفه» 37967: of «وهو صائم», and not of «احتجم وهو محرم»
        for text in [
            "ضعفه",
            "ضعيف",
            "وهو ضعيف",
            "ضعفه أحمد",
            "ليس بصحيح",
            "ولا يصح",
            "منكر جدا",
            "باطل",
            "لا أصل له",
        ] {
            assert_eq!(verdict(text, false), None, "{text}");
            let own = verdict(text, true).map(|v| v.stand);
            assert_eq!(own, Some(Stand::Against), "{text}");
        }
    }

    #[test]
    fn what_is_said_of_a_route_is_not_a_verdict() {
        // أبو داود 4949 first: read as "it is sound"
        for text in [
            "والصحيح عن معتمر عن عبد الله",
            "وهو الصحيح",
            "هذا صحيح",
            "والأول أصح",
            "هذا أصح من حديث الوليد",
            "أصح شيء في الباب",
            "الموقوف أصح",
            "صحيح موقوف",
            "مرسل صحيح",
            "صحيح عن شعبة",
            "ورفعه صحيح",
            "رفعه منكر",
            "وهو المحفوظ",
            "غير محفوظ",
            "صح عن عائشة",
            "هذا خطأ",
        ] {
            assert_eq!(stand(text), None, "{text}");
        }
    }

    #[test]
    fn a_word_on_narrators_a_condition_or_a_silence_is_not_a_verdict() {
        for text in [
            "رجاله رجال الصحيح",
            "ورجاله ثقات",
            "رواه الطبراني ورجاله ثقات",
            "رجال أحمد رجال الصحيح",
            "إسناد أحمد حسن",
            "فيه ابن لهيعة وهو ضعيف",
            "فيه ابن لهيعة وحديثه حسن",
            "صحيح الإسناد إن كان سمع من ابن أم مكتوم",
            "إسناده صحيح إن سلم من عنعنة ابن جريج",
            "سكت عنه المنذري",
            "نقل تحسين الترمذي وأقره",
            "ذكره في الموضوعات",
            "لا نعلم لهذا الحديث إسنادا صحيحا",
            "حديث صحيح وقد ضعفه بعضهم",
            "حسن غريب وإسناده ليس بالقوي",
            "",
            " . ",
        ] {
            assert_eq!(stand(text), None, "{text}");
        }
    }

    #[test]
    fn a_compilers_words_on_the_hadith_he_names_are_a_verdict_in_his_book_only() {
        let text = "حَدِيثُ أَبِي هُرَيْرَةَ حَدِيثٌ حَسَنٌ صَحِيحٌ";
        assert_eq!(verdict(text, true).map(|v| v.stand), Some(Stand::For));
        assert_eq!(verdict(text, false), None);
        assert_eq!(verdict("حديث ابن عمر أصح من حديث حسن", true), None);
        assert_eq!(verdict("حديث علي ليس حديث صحيح", true), None);
        // of the words quoted in another's book, not of this text
        assert_eq!(verdict("غريب بهذا اللفظ", false), None);
        assert!(verdict("غريب بهذا اللفظ", true).is_some());
    }
}
