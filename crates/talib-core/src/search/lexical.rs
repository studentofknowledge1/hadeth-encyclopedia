//! The engine's handling of a query word: the separators, the letters and harakat of a word (by position),
//! wildcards, and the spelling variants. Every function is checked against a golden file.

/// The eight harakat U+064B..U+0652.
const HARAKAT: &str = "\u{064B}\u{064C}\u{064D}\u{064E}\u{064F}\u{0650}\u{0651}\u{0652}";
const SHADDA: char = '\u{0651}';
const TATWEEL: char = '\u{0640}';
/// A query is split into words on these.
const SEPARATORS: &str = " \r\n\t!@$%^&()_={}|\\:\"/.,<>،؛×÷;«»[]";

/// A word without tatweel and harakat (ASCII lower-cased), and its harakat as `(position, haraka)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LettersAndMarks {
    /// The letters.
    pub letters: String,
    /// `(position, haraka)`: the d-th haraka after n letters is at `2n + d + 1`.
    pub marks: Vec<(u32, char)>,
}

impl LettersAndMarks {
    /// The marks as the master stores them: `"<position>:<haraka>"`.
    #[must_use]
    pub fn mark_keys(&self) -> Vec<String> {
        self.marks.iter().map(|(p, c)| format!("{p}:{c}")).collect()
    }
}

/// Whether two marks as stored (`"<position>:<haraka>"`) are the same haraka on the same letter. Which of a letter's
/// signs was written first says nothing of the word: the shadda stands before its vowel in the texts, and after it as
/// Unicode orders them, so as most keyboards and pages give them.
#[must_use]
pub fn same_mark(a: &str, b: &str) -> bool {
    let read = |m: &str| -> Option<(u32, char)> {
        let (at, haraka) = m.split_once(':')?;
        // the d-th haraka after n letters is at 2n + d + 1
        Some((
            (at.parse::<u32>().ok()?.checked_sub(1)?) / 2,
            haraka.chars().next()?,
        ))
    };
    a == b || (a.as_bytes().last() == b.as_bytes().last() && read(a) == read(b))
}

/// Splits a word into its letters and its harakat with their positions.
#[must_use]
pub fn letters_and_marks(s: &str) -> LettersAndMarks {
    let mut letters = String::new();
    let mut n_letters: u32 = 0;
    let mut marks = Vec::new();
    let mut after = 0u32;
    for ch in s.chars() {
        if ch == TATWEEL {
            continue;
        }
        if HARAKAT.contains(ch) {
            marks.push((2 * n_letters + after + 1, ch));
            after += 1;
        } else {
            letters.push(ch.to_ascii_lowercase());
            n_letters += 1;
            after = 0;
        }
    }
    LettersAndMarks { letters, marks }
}

/// The words of a number or a name as the Content index cuts them: split on the separators, letters only (no tatweel or harakat,
/// ASCII lower-cased). Unlike [`query_words`] it keeps `+` and `-`.
#[must_use]
pub fn index_words(text: &str) -> Vec<String> {
    text.split(|c: char| SEPARATORS.contains(c))
        .map(|w| letters_and_marks(w).letters)
        .filter(|w| !w.is_empty())
        .collect()
}

/// Whether a character parts the words of a text in the index: the separators of a query, and the dash and the question
/// mark, which have a meaning of their own in a query («رسول الله -صلى» holds the phrase «الله صلى»).
#[must_use]
pub fn parts_words(c: char) -> bool {
    SEPARATORS.contains(c) || matches!(c, '-' | '?' | '\u{061F}')
}

/// The words of a text as the index of the texts holds them, as written (harakat and tatweel kept), none empty.
pub fn text_words(text: &str) -> impl Iterator<Item = &str> {
    text.split(parts_words).filter(|w| !w.is_empty())
}

/// Characters that change nothing in a word: tatweel, zero-width space/non-joiner/joiner, the bidi marks and
/// embeddings, the Arabic letter mark, the soft hyphen and the BOM. Typeset or pasted text carries them.
fn is_invisible(c: char) -> bool {
    matches!(
        c,
        TATWEEL
            | '\u{200B}'..='\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2066}'..='\u{2069}'
            | '\u{061C}'
            | '\u{00AD}'
            | '\u{FEFF}'
    )
}

/// A query as typed or pasted, made plain before the engine reads it: any Unicode white space is a space (a
/// separator), the invisible characters are dropped, the Persian-keyboard letters ی and ک become ي and ك, and the
/// shadda stands before the vowel of its letter, as in the texts. Without this a word drawn with tatweel loses its
/// analyses (the dictionary has no such word) and a pasted word with a bidi mark matches nothing.
#[must_use]
pub fn normalise_query(text: &str) -> String {
    let plain: String = text
        .chars()
        .filter(|&c| !is_invisible(c))
        .map(|c| match c {
            '\u{06CC}' => 'ي',
            '\u{06A9}' => 'ك',
            c if c.is_whitespace() => ' ',
            c => c,
        })
        .collect();
    if !plain.contains(SHADDA) {
        return plain;
    }
    let mut out = String::with_capacity(plain.len());
    let mut signs: Vec<char> = Vec::new();
    for c in plain.chars().chain(['\0']) {
        if HARAKAT.contains(c) {
            signs.push(c);
            continue;
        }
        signs.sort_by_key(|&s| s != SHADDA);
        out.extend(signs.drain(..));
        out.push(c);
    }
    out.pop();
    out
}

/// A query without its vowel signs (the harakat, the dagger alef, the signs of the Quran's text), or `None` when it
/// has none.
#[must_use]
pub fn without_signs(text: &str) -> Option<String> {
    let sign = |c: char| {
        HARAKAT.contains(c) || matches!(c, '\u{0670}' | '\u{0653}' | '\u{06D6}'..='\u{06ED}')
    };
    text.contains(sign)
        .then(|| text.chars().filter(|&c| !sign(c)).collect())
}

/// The words of a query: trims `+- `, splits on the separators, drops the `+`/`-` operator of a word.
#[must_use]
pub fn query_words(text: &str) -> Vec<String> {
    let trimmed = text.trim_matches(|c| c == '+' || c == '-' || c == ' ');
    trimmed
        .split(|c: char| SEPARATORS.contains(c))
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut cs = w.chars();
            match (cs.next(), w.chars().count()) {
                (Some('+' | '-'), n) if n > 1 => cs.collect(),
                _ => w.to_string(),
            }
        })
        .collect()
}

fn is_qmark(c: char) -> bool {
    c == '?' || c == '\u{061F}'
}

/// An anchored regular expression for a pattern with wildcards (`?` one letter, `*` any letters), or
/// `None` without wildcards. Quirks of the engine are kept.
#[must_use]
pub fn wildcard_regex(letters: &str) -> Option<String> {
    let l: Vec<char> = letters.chars().collect();
    if !l.iter().any(|&c| c == '*' || is_qmark(c)) {
        return None;
    }
    let skip = |mut i: usize| {
        while i < l.len() && (l[i] == '*' || l.get(i + 1).is_some_and(|&c| is_qmark(c))) {
            i += 1;
        }
        i
    };
    let mut rx = String::from("^");
    let mut i = 0;
    if l.first() == Some(&'*') {
        rx = String::from("^.*");
        i = skip(0);
    }
    while i < l.len() {
        let c = l[i];
        if is_qmark(c) {
            let mut n = 1;
            while l.get(i + 1) == Some(&'*') {
                i += 1;
                n += 1;
            }
            rx.push_str(&".".repeat(n));
            i += 1;
        } else if c == '*' {
            if i == l.len() - 1 {
                rx.push_str(".*");
                return Some(rx);
            }
            rx.push_str(".*");
            i = skip(i);
        } else {
            rx.push_str(&regex::escape(&c.to_string()));
            i += 1;
        }
    }
    rx.push('$');
    Some(rx)
}

const MS_LETTER: [(char, char); 10] = [
    ('ا', 'أ'),
    ('أ', 'ا'),
    ('إ', 'ا'),
    ('ا', 'إ'),
    ('إ', 'أ'),
    ('أ', 'إ'),
    ('آ', 'أ'),
    ('أ', 'آ'),
    ('آ', 'ا'),
    ('ا', 'آ'),
];
const MS_GROUP: [(&str, &str); 4] = [
    ("يء", "ئ"),
    ("ىء", "ئ"),
    ("وء", "ؤ"),
    ("لا\u{064B}", "ل\u{064B}ا"),
];
const MS_FINAL: [(char, char); 6] = [
    ('ة', 'ه'),
    ('ه', 'ة'),
    ('ي', 'ى'),
    ('ى', 'ي'),
    ('ت', 'ة'),
    ('ة', 'ت'),
];
/// Words with more variants than this get none (`misspell_count`).
pub const MISSPELL_LIMIT: u128 = 64;

fn find_from(w: &[char], pat: &[char], start: usize) -> Option<usize> {
    if pat.is_empty() || start > w.len() || w.len() < pat.len() {
        return None;
    }
    (start..=w.len() - pat.len()).find(|&i| w[i..i + pat.len()] == *pat)
}

fn ms_final(w: &[char], out: &mut Vec<String>) {
    for (a, b) in MS_FINAL {
        if w.last() == Some(&a) {
            let mut v: String = w[..w.len() - 1].iter().collect();
            v.push(b);
            out.push(v);
        }
    }
}

fn ms_group(w: &[char], start: usize, out: &mut Vec<String>) {
    for (a, b) in MS_GROUP {
        let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
        let (i, from, to) = match find_from(w, &a, start) {
            Some(i) => (i, &a, &b),
            None => match find_from(w, &b, start) {
                Some(i) => (i, &b, &a),
                None => continue,
            },
        };
        let mut v: Vec<char> = w[..i].to_vec();
        v.extend(to);
        v.extend(&w[i + from.len()..]);
        out.push(v.iter().collect());
        ms_group(&v, i + 1, out);
        ms_final(&v, out);
    }
}

fn ms_letter(w: &[char], start: usize, out: &mut Vec<String>) {
    for i in start..w.len() {
        for (a, b) in MS_LETTER {
            if w[i] == a {
                let mut v = w.to_vec();
                v[i] = b;
                out.push(v.iter().collect());
                ms_letter(&v, i + 1, out);
                ms_group(&v, 0, out);
                ms_final(&v, out);
            }
        }
    }
}

/// The engine's spelling variants of `word` (not including it), in order.
#[must_use]
pub fn misspell_variants(word: &str) -> Vec<String> {
    let w: Vec<char> = word.trim_matches('*').chars().collect();
    let mut out = Vec::new();
    if !w.is_empty() {
        ms_letter(&w, 0, &mut out);
        ms_group(&w, 0, &mut out);
        ms_final(&w, &mut out);
    }
    out
}

/// The engine's estimate of the number of variants.
#[must_use]
pub fn misspell_count(word: &str) -> u128 {
    let mut n: u128 = 1;
    for ch in word.chars() {
        let k = MS_LETTER.iter().filter(|(a, _)| *a == ch).count() as u128;
        n = n.saturating_mul(1 + k);
    }
    let mut stale = n;
    let mut extra: u128 = 0;
    for (a, b) in MS_GROUP {
        let hits = word.matches(a).count() as u128;
        if hits == 0 {
            stale = word.matches(b).count() as u128;
            if stale == 0 {
                continue;
            }
        }
        extra += hits + stale;
    }
    (extra + 1).saturating_mul(n)
}

/// The word and, when it has at most [`MISSPELL_LIMIT`] variants and `misspell` is on, its variants.
#[must_use]
pub fn word_variants(word: &str, misspell: bool) -> Vec<String> {
    let mut v = vec![word.to_string()];
    if misspell && misspell_count(word) <= MISSPELL_LIMIT {
        v.extend(misspell_variants(word));
    }
    v
}

/// The letters a writer often puts one for another, tried for every such letter of a word (`near_variants`).
const NEAR_LETTER: [&[char]; 1] = [&['ا', 'أ', 'إ', 'آ']];
/// The same at the end of a word.
const NEAR_FINAL: [&[char]; 2] = [&['ة', 'ه'], &['ى', 'ي']];
/// A hamza left out of its seat, tried when no other spelling of the word is known.
const NEAR_SEAT: [&[char]; 2] = [&['و', 'ؤ'], &['ي', 'ى', 'ئ']];
/// The most spellings tried: six alefs in a word, and its last letter.
const NEAR_LIMIT: usize = 8192;

/// The letters that may stand for `c`, of `groups`.
fn one_of(groups: &[&'static [char]], c: char) -> Option<&'static [char]> {
    groups.iter().find(|g| g.contains(&c)).copied()
}

/// Every spelling of `word` with, for each letter, those `choices` gives for it (told whether it is the last); the word
/// alone when they are more than [`NEAR_LIMIT`].
fn spellings(word: &str, choices: impl Fn(char, bool) -> Option<&'static [char]>) -> Vec<String> {
    let chars: Vec<char> = word.chars().collect();
    let last = chars
        .iter()
        .rposition(|&c| !HARAKAT.contains(c) && c != TATWEEL);
    let mut out = vec![String::with_capacity(word.len() + 4)];
    for (i, &c) in chars.iter().enumerate() {
        let Some(choices) = choices(c, Some(i) == last) else {
            out.iter_mut().for_each(|s| s.push(c));
            continue;
        };
        if out.len() * choices.len() > NEAR_LIMIT {
            return vec![word.to_owned()];
        }
        out = out
            .iter()
            .flat_map(|s| choices.iter().map(move |&x| format!("{s}{x}")))
            .collect();
    }
    out
}

/// The letters for one another of [`NEAR_FINAL`] in the last letter.
fn near_final(c: char, last: bool) -> Option<&'static [char]> {
    last.then(|| one_of(&NEAR_FINAL, c)).flatten()
}

/// How many times rarer than its other ending a word as typed must be to be read as that one: «الجنه» is in 6 texts
/// and «الجنة» in 8,812, but «علي» in 49,304 and «على» in 69,315.
const RARER: usize = 100;

/// The word and the spellings of it that a search *without* it leaves out, when misspellings are forgiven. Fewer than
/// a search *for* it finds ([`near_variants`]): there a text too many is seen, and here one too many is lost unseen.
/// So only what was typed, with what a hurried hand leaves out: the hamza of an alef typed bare («الايمان» is also
/// «الإيمان» and «الأيمان», but «الإيمان» is itself alone), and the other ending (ه or ة, ي or ى) when the word as typed
/// is in no text, or in far fewer ([`RARER`]). `rows`: how many texts have a spelling. A word with wildcards is itself.
#[must_use]
pub fn excluded_variants(
    word: &str,
    rows: impl Fn(&str) -> usize,
    analysed: impl Fn(&str) -> bool,
) -> Vec<String> {
    let mut out = vec![word.to_owned()];
    if wildcard_regex(word).is_some() {
        return out;
    }
    let alef = |c: char| (c == 'ا').then_some(NEAR_LETTER[0]);
    let counted = |of: Vec<String>| -> Vec<(String, usize)> {
        of.into_iter()
            .map(|v| {
                let n = rows(&v);
                (v, n)
            })
            .collect()
    };
    let sum = |of: &[(String, usize)]| of.iter().map(|(_, n)| n).sum::<usize>();
    let typed = counted(spellings(word, |c, _| alef(c)));
    let mut ended = spellings(word, |c, last| alef(c).or_else(|| near_final(c, last)));
    ended.retain(|v| typed.iter().all(|(t, _)| t != v));
    let ended = counted(ended);
    let other = sum(&typed) * RARER < sum(&ended);
    let known = |of: &[(String, usize)]| -> Vec<String> {
        of.iter()
            .filter(|(v, n)| *n > 0 && v != word)
            .map(|(v, _)| v.clone())
            .collect()
    };
    out.extend(known(&typed));
    if other {
        out.extend(known(&ended));
    }
    if sum(&typed) + sum(&ended) == 0 && !analysed(word) {
        out.extend(
            typed
                .into_iter()
                .chain(ended)
                .map(|(v, _)| v)
                .filter(|v| v != word && analysed(v)),
        );
    }
    out
}

/// The word and its spellings that the texts have (`known`, of a word's letters), for the nearest search
/// ([`crate::search::nearest`]): the hamza of an alef, ة and ه, ى and ي forgiven however many alefs it has (the
/// engine's own variants, [`word_variants`], stop at three), with the engine's own; and a hamza left out of its seat
/// (المومن) when none of these is known. When the texts have no spelling of it at all, those that can be analysed
/// (`analysed`, for the searches by root and by stem). A word with wildcards has the engine's variants.
#[must_use]
pub fn near_variants(
    word: &str,
    known: impl Fn(&str) -> bool,
    analysed: impl Fn(&str) -> bool,
) -> Vec<String> {
    let engine = word_variants(word, true);
    if wildcard_regex(word).is_some() {
        return engine;
    }
    let known = |v: &String| known(&letters_and_marks(v).letters);
    let mut seen = std::collections::HashSet::from([word.to_owned()]);
    let mut out = vec![word.to_owned()];
    let near = spellings(word, |c, last| {
        one_of(&NEAR_LETTER, c).or_else(|| near_final(c, last))
    });
    let tried: Vec<String> = engine.into_iter().chain(near).collect();
    out.extend(
        tried
            .iter()
            .filter(|v| known(v) && seen.insert((*v).clone()))
            .cloned(),
    );
    if out.len() > 1 || known(&out[0]) {
        return out;
    }
    let seats: Vec<&'static [char]> = NEAR_LETTER.iter().chain(&NEAR_SEAT).copied().collect();
    out.extend(
        spellings(word, |c, last| {
            one_of(&seats, c).or_else(|| near_final(c, last))
        })
        .into_iter()
        .filter(known),
    );
    if out.len() == 1 && !analysed(word) {
        out.extend(
            tried
                .into_iter()
                .filter(|v| analysed(v) && seen.insert(v.clone())),
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Deserialize)]
    struct GoldWord {
        word: String,
        letters: String,
        marks: Vec<String>,
        wildcard: Option<String>,
        misspell_count: u128,
        misspell_variants: Option<Vec<String>>,
    }
    #[derive(Deserialize)]
    struct GoldQuery {
        text: String,
        words: Vec<String>,
    }
    #[derive(Deserialize)]
    struct Golden {
        words: Vec<GoldWord>,
        queries: Vec<GoldQuery>,
    }

    fn golden() -> Golden {
        serde_json::from_str(include_str!("../../tests/fixtures/lexical_golden.json"))
            .expect("golden file")
    }

    #[test]
    fn letters_and_marks_equal_the_golden_file() {
        for g in golden().words {
            let lm = letters_and_marks(&g.word);
            assert_eq!(lm.letters, g.letters, "letters of {:?}", g.word);
            assert_eq!(lm.mark_keys(), g.marks, "marks of {:?}", g.word);
        }
    }

    #[test]
    fn wildcard_regexes_equal_the_golden_file() {
        for g in golden().words {
            assert_eq!(
                wildcard_regex(&g.letters),
                g.wildcard,
                "pattern of {:?}",
                g.letters
            );
        }
    }

    #[test]
    fn misspelling_equals_the_golden_file() {
        for g in golden().words {
            assert_eq!(
                misspell_count(&g.word),
                g.misspell_count,
                "count of {:?}",
                g.word
            );
            assert_eq!(
                Some(misspell_variants(&g.word)),
                g.misspell_variants,
                "variants of {:?}",
                g.word
            );
        }
    }

    #[test]
    fn query_words_equal_the_golden_file() {
        for q in golden().queries {
            assert_eq!(query_words(&q.text), q.words, "words of {:?}", q.text);
        }
    }

    #[test]
    fn harakat_positions_follow_the_tokenswc_rule() {
        let lm = letters_and_marks("كَتَبَ");
        assert_eq!(lm.letters, "كتب");
        assert_eq!(lm.mark_keys(), ["3:\u{064E}", "5:\u{064E}", "7:\u{064E}"]);
        let two = letters_and_marks("اَّ");
        assert_eq!(two.mark_keys(), ["3:\u{064E}", "4:\u{0651}"]);
    }

    #[test]
    fn tatweel_is_skipped_and_ascii_is_folded() {
        assert_eq!(letters_and_marks("ـAـbـ").letters, "ab");
    }

    #[test]
    fn a_query_loses_tatweel_and_invisible_marks() {
        assert_eq!(normalise_query("صـلاة"), "صلاة");
        assert_eq!(normalise_query("حـــدثنا"), "حدثنا");
        // RLM after a word, ZWNJ and ZWJ inside one, a BOM and bidi embeddings around it
        assert_eq!(normalise_query("رسول\u{200F}"), "رسول");
        assert_eq!(normalise_query("ر\u{200C}س\u{200D}ول"), "رسول");
        assert_eq!(
            normalise_query("\u{FEFF}\u{202B}قال\u{202C}\u{2067}\u{2069}"),
            "قال"
        );
        assert_eq!(normalise_query("\u{200B}\u{200E}\u{061C}\u{00AD}"), "");
    }

    #[test]
    fn any_white_space_of_a_query_separates_its_words() {
        assert_eq!(normalise_query("قال\u{00A0}رسول"), "قال رسول");
        assert_eq!(
            query_words(&normalise_query("قال\u{2009}رسول\u{3000}الله\u{202F}ص")),
            ["قال", "رسول", "الله", "ص"]
        );
    }

    #[test]
    fn the_shadda_and_its_vowel_are_the_same_signs_in_either_order() {
        let (first, last) = ("الدّ\u{0650}ين", "الد\u{0650}\u{0651}ين");
        assert_eq!(normalise_query(last), "الد\u{0651}\u{0650}ين");
        assert_eq!(normalise_query(first), normalise_query(last));
        // at the end of a word, and of the text
        assert_eq!(
            normalise_query("ثم\u{064E}\u{0651} رب\u{064B}\u{0651}"),
            "ثم\u{0651}\u{064E} رب\u{0651}\u{064B}"
        );
        assert!(same_mark("7:\u{0651}", "8:\u{0651}"));
        assert!(!same_mark("7:\u{0651}", "9:\u{0651}"));
        assert!(!same_mark("7:\u{0651}", "7:\u{0650}"));
        assert!(!same_mark("8:\u{0651}", "9:\u{0651}"));
    }

    #[test]
    fn a_text_loses_its_signs_only_when_it_has_some() {
        assert_eq!(
            without_signs("الد\u{0650}\u{0651}ينُ").as_deref(),
            Some("الدين")
        );
        assert_eq!(without_signs("هـ\u{0670}ذا").as_deref(), Some("هـذا"));
        assert_eq!(without_signs("الدين النصيحة"), None);
    }

    #[test]
    fn persian_keyboard_letters_become_arabic_ones() {
        assert_eq!(normalise_query("علی"), "علي");
        assert_eq!(normalise_query("کتاب"), "كتاب");
    }

    #[test]
    fn a_plain_query_is_unchanged() {
        for q in ["كَتَبَ", "قال رسول الله", "كت* ك?ب", "+الصلاة -الزكاة", "abc"]
        {
            assert_eq!(normalise_query(q), q);
        }
    }

    #[test]
    fn wildcard_free_words_have_no_pattern() {
        assert_eq!(wildcard_regex("كتاب"), None);
    }

    #[test]
    fn near_variants_forgive_a_long_word_and_keep_what_the_texts_have() {
        let near =
            |word: &str, texts: &[&str]| near_variants(word, |l| texts.contains(&l), |_| false);
        // four alefs: past the engine's limit
        assert_eq!(word_variants("الاستئذانات", true).len(), 1);
        assert_eq!(
            near("الاحاديثات", &["الأحاديثات"]),
            ["الاحاديثات", "الأحاديثات"]
        );
        assert_eq!(
            near("الايمان", &["الإيمان", "الأيمان"]),
            ["الايمان", "الأيمان", "الإيمان"]
        );
        assert_eq!(near("النظافه", &["النظافة"]), ["النظافه", "النظافة"]);
        assert_eq!(near("الي", &["إلى"]), ["الي", "إلى"]);
        // the harakat typed stay
        assert_eq!(near("اَحب", &["أحب"]), ["اَحب", "أَحب"]);
        // a hamza left out of its seat, only when the word is not known
        assert_eq!(near("المومن", &["المؤمن"]), ["المومن", "المؤمن"]);
        assert_eq!(near("يوم", &["يوم", "يؤم"]), ["يوم"]);
        assert_eq!(near("كتب", &[]), ["كتب"]);
        assert_eq!(near(&"ا".repeat(12), &["ا"]).len(), 1);
        // a word the texts have in no spelling: the one that can be analysed
        assert_eq!(
            near_variants("ايمانكن", |_| false, |v| v == "إيمانكن"),
            ["ايمانكن", "إيمانكن"]
        );
    }

    #[test]
    fn a_word_left_out_takes_no_neighbour_with_it() {
        let out = |word: &str, texts: &[(&str, usize)]| {
            let rows = |v: &str| texts.iter().find(|(t, _)| *t == v).map_or(0, |t| t.1);
            excluded_variants(word, rows, |_| false)
        };
        let faith = [("الإيمان", 1258), ("الأيمان", 148)];
        assert_eq!(out("الإيمان", &faith), ["الإيمان"]);
        assert_eq!(out("الايمان", &faith), ["الايمان", "الأيمان", "الإيمان"]);
        // two words of the texts that differ in their last letter
        let on = [("على", 69_315), ("علي", 49_304)];
        assert_eq!(out("على", &on), ["على"]);
        assert_eq!(out("علي", &on), ["علي"]);
        // the other ending, when the word as typed is hardly one
        assert_eq!(
            out("الجنه", &[("الجنه", 6), ("الجنة", 8812)]),
            ["الجنه", "الجنة"]
        );
        assert_eq!(out("الجنة", &[("الجنه", 6), ("الجنة", 8812)]), ["الجنة"]);
        assert_eq!(out("الصلاه", &[("الصلاة", 9)]), ["الصلاه", "الصلاة"]);
        assert_eq!(out("كت*", &[]), ["كت*"]);
        assert_eq!(out("كتب", &[]), ["كتب"]);
        // a word of no text: the spelling that can be analysed
        assert_eq!(
            excluded_variants("ايمانكن", |_| 0, |v| v == "إيمانكن"),
            ["ايمانكن", "إيمانكن"]
        );
    }

    #[test]
    fn a_word_without_variants_is_alone() {
        assert_eq!(word_variants("كتب", true), ["كتب"]);
        assert_eq!(word_variants("أحمد", false), ["أحمد"]);
    }
}
