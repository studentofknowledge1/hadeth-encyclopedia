//! What is typed before the words looked for and names nothing («حديث عن الابتسامة»), as a search engine is asked.

use crate::filter::fold;

/// Each opens a query; the longest that does is taken off, once.
const LEADS: [&str; 22] = [
    "حديث عن",
    "حديث في",
    "حديث",
    "أحاديث عن",
    "أحاديث في",
    "أحاديث حول",
    "أحاديث",
    "حديث نبوي عن",
    "أحاديث نبوية عن",
    "الحديث عن",
    "الأحاديث عن",
    "صحة حديث",
    "ما صحة حديث",
    "درجة حديث",
    "شرح حديث",
    "تخريج حديث",
    "نص حديث",
    "معنى",
    "ما معنى",
    "معنى كلمة",
    "ما معنى كلمة",
    "معنى حديث",
];

/// A query without what opens it and names nothing, as it was typed; `None` when nothing does, or nothing is left.
#[must_use]
pub fn without_lead(text: &str) -> Option<String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let typed: Vec<String> = words.iter().map(|w| fold(w)).collect();
    let most = LEADS
        .iter()
        .map(|lead| lead.split(' ').map(fold).collect::<Vec<_>>())
        .filter(|lead| typed.starts_with(lead))
        .map(|lead| lead.len())
        .max()?;
    let rest = words[most..].join(" ");
    (rest.chars().filter(|c| c.is_alphabetic()).count() > 1).then_some(rest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_opens_a_query_and_names_nothing_is_taken_off() {
        for (typed, rest) in [
            ("حديث عن الابتسامة", Some("الابتسامة")),
            ("  حَديثٌ  عن بِرّ الوالدين", Some("بِرّ الوالدين")),
            ("احاديث الصيام", Some("الصيام")),
            ("صحة حديث إنما الأعمال بالنيات", Some("إنما الأعمال بالنيات")),
            ("ما معنى كلمة الجعظري", Some("الجعظري")),
            ("معني الحياء", Some("الحياء")),
            // whole words, at the beginning alone
            ("الحديث القدسي", None),
            ("بر الوالدين حديث عن", None),
            ("حديثا عن الغضب", None),
            ("صحة الصلاة", None),
            ("شرح الصدر", None),
            // something is left
            ("حديث عن", None),
            ("حديث و", None),
            ("معنى", None),
            ("", None),
        ] {
            assert_eq!(without_lead(typed).as_deref(), rest, "{typed}");
        }
    }
}
