//! Common words the edition links to a man: «الإيمان بضع وسبعون شُعْبَةً» (صحيح مسلم 35) names no شعبة بن الحجاج, and
//! «قال أبي», my father, no أبي بن كعب. They are mistakes of the data's source. `content.db` keeps them as they
//! are (it is not changed), so they are put right where it is read: the text is given without
//! the element round the word ([`clear`]), and the lists and counts of the man's places leave them out ([`strike`],
//! [`miscounted`], [`is_no_man`]).
//!
//! The list is of exact places, each read in its text. A word whose reading is in doubt is not in it, nor is a man whose
//! name is only printed with wrong vowels. No other man is put in a place of a wrong one.
//! The list is not complete: not every word linked to a man was read.

use crate::markup_index::NAME_FORM_TAG;

const NARRATOR: &str = "راوي";
const MAN: &str = "علم_رجل";

/// The element's tag, its `ربط`, its words as the text writes them, and the nodes where they are no name of that man.
type Word = (&'static str, i64, &'static str, &'static [i64]);

#[rustfmt::skip]
static WORDS: &[Word] = &[
    // my father, read as the name «أُبَيّ»
    (MAN, 193, "أَبِي", &[17156, 26190, 51667, 52657, 54360, 59907, 62867, 65839, 90029, 90048, 96160, 103942, 105769, 119109, 120263, 121453, 129700, 134726, 145388, 145537, 164527, 167205, 167237, 171628, 171681, 172404, 172462, 172667, 186471, 193524, 212282, 213316, 219269, 223749, 266459, 280889, 287204, 294604, 306509, 315779, 337385]),
    // my father
    (MAN, 2954, "بِأَبِي", &[139328, 212283, 335369, 336081]),
    (MAN, 2954, "وَأَبِي", &[218859]),
    // to me, over me; perhaps I
    (MAN, 18953, "عَلَيَّ", &[57695, 58924, 61840, 96168, 101869, 150541, 153439, 235806, 273087, 281522]),
    (MAN, 18953, "عَلِيَّ", &[58021]),
    (MAN, 18953, "وَلَعَلِّي", &[28288]),
    (MAN, 18953, "لَعَلِّي", &[51367, 93184, 140964, 165309, 259714, 327384, 329093]),
    // on, over
    (MAN, 18946, "عَلَى", &[49724, 185409]),
    // a branch: «الإيمان بضع وسبعون شعبة»
    (NARRATOR, 2779, "شُعْبَةً", &[11703]),
    // a branch
    (MAN, 15384, "شُعْبَةً", &[25525]),
    // once; utterly weak
    (MAN, 22662, "مَرَّةً", &[151258]),
    (MAN, 22662, "بِمَرَّةٍ", &[211591]),
    // he lived long
    (MAN, 19245, "عُمِّرَ", &[40913]),
    // he made peace
    (MAN, 15526, "صَالَحَ", &[57931]),
    // the sound ones of the chains
    (MAN, 12005, "حِسَانِ", &[199118]),
    // and it was added
    (MAN, 13854, "وَزِيدَ", &[190779]),
    // drowsy
    (MAN, 14970, "وَسْنَانُ", &[121006]),
    // unless one adds
    (MAN, 25180, "يَزِيدَ", &[198816, 198950, 199100, 200195]),
    // a bearer of good news
    (MAN, 9927, "بَشِيرُ", &[19171]),
    (MAN, 9927, "بَشِيرٌ", &[118445]),
    // the stipend of the freed
    (MAN, 18692, "عَطَاءُ", &[93101]),
    // level ground
    (MAN, 14998, "سَهْلٍ", &[296097]),
    // a hadith that is established
    (MAN, 10990, "ثَابِتٌ", &[123499]),
    // a partner of mine
    (MAN, 15349, "شَرِيكٌ", &[16373, 70465, 80834, 184246]),
    // what is rightly transmitted
    (MAN, 8824, "وَالْمَحْفُوظُ", &[45509]),
    // the kohl
    (MAN, 8700, "الْكُحْلِ", &[49479]),
    // the share in a slave
    (MAN, 8011, "الشَّقِيصِ", &[172195]),
    // a group of narrators
    (MAN, 11492, "جَمَاعَةٌ", &[122356]),
    (MAN, 11492, "جَمَاعَةٍ", &[122376]),
    // an angel
    (MAN, 23459, "مَلَكٌ", &[151517]),
    // the collector of the alms
    (MAN, 23077, "مُصَدِّقًا", &[276911]),
    // and the rest of its chain
    (MAN, 10937, "وَتَمَامُ", &[48363]),
    // whom we named
    (MAN, 14967, "سَمَّيْنَا", &[197585]),
    // a man of means
    (MAN, 23612, "مُوسِرٌ", &[172683]),
    // with this completeness: «لم يرو هذا الحديث عن الزهري بهذا التمام إلا…»
    (MAN, 6837, "التَّمَامِ", &[334004, 339770]),
    // a stipend: «فلم يقبل عطاء ولا ديوانا»
    (MAN, 18692, "عَطَاءً", &[235920]),
    // «رضوان الله عليه», said of a man
    (MAN, 13464, "رِضْوَانُ", &[296135]),
    // the share in a slave
    (MAN, 15430, "شَقِيصًا", &[172201]),
    // a steward
    (MAN, 20807, "قَهْرَمَانٌ", &[63346, 197718]),
    // a hadith of the people of Khurasan
    (MAN, 12771, "خُرَاسَانِيٌّ", &[27106]),
    // my headman
    (MAN, 18635, "عَرِيفِي", &[274251]),
    // the valley by Mecca
    (MAN, 6474, "الْأَبْطَحَ", &[206137]),
    // the land of al-Yamama
    (MAN, 9528, "الْيَمَامَةِ", &[140683]),
    // my father: Ibn Hanbal, said by his son
    (NARRATOR, 398, "أَبِي", &[172858]),
];

/// Of the nodes of [`WORDS`], those that name the same man elsewhere, and rightly: they stay among his places.
#[rustfmt::skip]
static NAMED_TOO: &[(&str, i64, &[i64])] = &[
    (MAN, 18953, &[57695, 58924, 61840, 273087, 281522, 327384, 329093]),
    (NARRATOR, 398, &[172858]),
];

/// The forms of a narrator's name (`اسم`) those words are counted under.
#[rustfmt::skip]
static FORMS: &[(i64, &str, &[i64])] = &[
    (2779, "شعبة", &[11703]),
    (398, "أبي", &[172858]),
];

/// The entries of the index of men that have no place but these words: no men.
#[rustfmt::skip]
static NO_MEN: &[i64] = &[6474, 8011, 8700, 8824, 9528, 11492, 12771, 13464, 14967, 15430, 18635, 18946, 20807, 23077, 23459, 23612];

/// The text of a node without the elements of [`WORDS`]: the words stay, with what is inside the element.
#[must_use]
pub fn clear(node: i64, content: String) -> String {
    let mut content = content;
    for &(tag, link, word, nodes) in WORDS {
        if nodes.binary_search(&node).is_ok() {
            content = without(&content, tag, link, word);
        }
    }
    content
}

/// `content` without the opening and closing tags of each `<tag ربط="link">` whose words are `word`.
fn without(content: &str, tag: &str, link: i64, word: &str) -> String {
    let (open, close) = (format!("<{tag} "), format!("</{tag}>"));
    let link = format!("ربط=\"{link}\"");
    let mut out = String::with_capacity(content.len());
    let mut rest = content;
    while let Some(at) = rest.find(&open) {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let whole = rest.find('>').and_then(|head| {
            let inside = &rest[head + 1..];
            // these elements hold no other of their tag: checked on every place (tests/not_names_real.rs)
            let end = inside.find(&close)?;
            (rest[..head].split_whitespace().any(|a| a == link) && words_of(&inside[..end]) == word)
                .then_some((&inside[..end], head + 1 + end + close.len()))
        });
        if let Some((inside, length)) = whole {
            out.push_str(inside);
            rest = &rest[length..];
        } else {
            out.push_str(&open);
            rest = &rest[open.len()..];
        }
    }
    out.push_str(rest);
    out
}

/// The words of a piece of markup, without the tags and the marks round them.
fn words_of(markup: &str) -> String {
    let text: String = markup
        .split('<')
        .enumerate()
        .map(|(i, part)| match part.split_once('>') {
            Some((_, words)) if i > 0 => words,
            _ => part,
        })
        .collect();
    text.trim_matches(|c: char| !c.is_alphabetic()).to_owned()
}

/// Takes out of the nodes of `<tag ربط="link">`, as the markup index keeps them, those that do not name the man. `tag`
/// may be that of a form of his name ([`crate::markup_index::name_form_tag`]).
pub(crate) fn strike(tag: &str, link: i64, nodes: &mut Vec<i64>) {
    if let Some(form) = tag.strip_prefix(NAME_FORM_TAG) {
        for (_, _, wrong) in FORMS.iter().filter(|f| f.0 == link && f.1 == form) {
            nodes.retain(|n| !wrong.contains(n));
        }
        return;
    }
    let named_too = |n: &i64| {
        NAMED_TOO
            .iter()
            .any(|w| w.0 == tag && w.1 == link && w.2.contains(n))
    };
    for (_, _, _, wrong) in WORDS.iter().filter(|w| w.0 == tag && w.1 == link) {
        nodes.retain(|n| wrong.binary_search(n).is_err() || named_too(n));
    }
}

/// How many of the occurrences the data counts for a form of a narrator's name are none of his.
pub(crate) fn miscounted(narrator: i64, form: Option<&str>) -> i64 {
    FORMS
        .iter()
        .filter(|f| f.0 == narrator && Some(f.1) == form)
        .map(|f| i64::try_from(f.2.len()).unwrap_or(0))
        .sum()
}

/// Whether an entry of the index of men is no man, but a common word.
pub(crate) fn is_no_man(item: i64) -> bool {
    NO_MEN.contains(&item)
}

/// Every word of the list with a node it stands in: `(tag, link, words, node)`.
pub fn places() -> impl Iterator<Item = (&'static str, i64, &'static str, i64)> {
    WORDS
        .iter()
        .flat_map(|&(tag, link, word, nodes)| nodes.iter().map(move |&n| (tag, link, word, n)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nodes_of_a_word_are_ascending() {
        for (_, _, word, nodes) in WORDS {
            assert!(nodes.is_sorted_by(|a, b| a < b), "{word}");
        }
    }

    #[test]
    fn a_common_word_loses_its_link_and_keeps_its_meaning() {
        let text = "وَسَبْعُونَ <راوي اسم=\"شعبة\" ربط=\"2779\" نوع=\"رواة_الحديث\"><غريب ربط=\"7452\">شُعْبَةً </غريب></راوي>، عن <راوي ربط=\"2779\">شُعْبَةُ </راوي>";
        assert_eq!(
            clear(11703, text.to_owned()),
            "وَسَبْعُونَ <غريب ربط=\"7452\">شُعْبَةً </غريب>، عن <راوي ربط=\"2779\">شُعْبَةُ </راوي>"
        );
        assert_eq!(clear(11704, text.to_owned()), text, "another text");
    }

    #[test]
    fn a_word_is_known_with_its_marks_round_it_and_the_man_beside_it_stays() {
        // the word as the list has it: its shadda stands before its vowel, as in the texts
        let (_, _, word, _) = places().find(|p| p.3 == 101_869).unwrap();
        let man = "<علم_رجل ربط=\"18953\">عَلِيٌّ </علم_رجل>";
        let another = format!("<علم_رجل ربط=\"7\">{word}</علم_رجل>");
        assert_eq!(
            clear(
                101_869,
                format!("{man}<علم_رجل ربط=\"18953\">{word} ، </علم_رجل>{another}")
            ),
            format!("{man}{word} ، {another}")
        );
    }

    #[test]
    fn markup_cut_short_is_left_as_it_is() {
        for text in [
            "<راوي ربط=\"2779\"",
            "<راوي ربط=\"2779\">شُعْبَةً",
            "<راوي ",
            "",
        ] {
            assert_eq!(clear(11703, text.to_owned()), text);
        }
    }

    #[test]
    fn the_places_of_the_man_leave_the_word_out() {
        let mut nodes = vec![11702, 11703, 11704];
        strike("راوي", 2779, &mut nodes);
        assert_eq!(nodes, [11702, 11704]);
        let mut nodes = vec![11703];
        strike("راوي", 2780, &mut nodes);
        strike("راوي اسم=وشعبة", 2779, &mut nodes);
        assert_eq!(nodes, [11703], "another narrator, another form");
        strike("راوي اسم=شعبة", 2779, &mut nodes);
        assert!(nodes.is_empty());
        // علي is named in 57695 as well, not in 96168
        let mut nodes = vec![57695, 96168];
        strike("علم_رجل", 18953, &mut nodes);
        assert_eq!(nodes, [57695]);
    }

    #[test]
    fn a_form_is_counted_without_the_word() {
        assert_eq!(miscounted(2779, Some("شعبة")), 1);
        assert_eq!(miscounted(2779, Some("وشعبة")), 0);
        assert_eq!(miscounted(2779, None), 0);
        assert!(is_no_man(8011) && !is_no_man(15384));
    }
}
