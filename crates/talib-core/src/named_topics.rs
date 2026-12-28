//! The topics that the words of a search name («بر الوالدين»), offered over its hits: the topic has the texts that say
//! it otherwise too (1,246, where the phrase is in 60). A wrong offer is worse than none, so the match is narrow:
//!
//! - named: the title is the words typed, in the order typed, less what opens a title («باب ما جاء في»);
//! - else its aspects: the title is the words typed after one opening («النهي عن الغضب», «فضل الحج»);
//! - and only when what was typed is in no text, the topics near it, by its rarest words ([`TopicIndex::near`]).
//!
//! The words are compared folded, without the article and the hamza; but a hamza typed is not another one («الإيمان» is
//! not «الأيمان»), and the order is kept («أنس بن مالك» is not «مالك بن أنس»).

use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};

use rusqlite::Connection;

use crate::filter::fold;
use crate::trees::subjects;

/// The most topics offered.
pub const MOST: usize = 3;
/// A topic of fewer texts is not offered: the search itself finds more.
const LEAST_TEXTS: usize = 10;

/// What opens a title, or what is typed, and names nothing.
const LEADS: [&str; 10] = [
    "باب ما جاء في",
    "باب في",
    "باب",
    "كتاب",
    "فصل",
    "ما جاء في",
    "حديث عن",
    "أحاديث عن",
    "أحاديث في",
    "أحاديث",
];
/// What opens the titles of the traits («من الأخلاق الذميمة الغيبة»).
const TRAITS: [&str; 2] = ["من الأخلاق الحميدة", "من الأخلاق الذميمة"];
/// What opens the title of an aspect of a topic.
const OPENINGS: [&str; 23] = [
    "النهي عن",
    "التحذير من",
    "الحث على",
    "التعوذ من",
    "الاستعاذة من",
    "فضل",
    "فضائل",
    "فضيلة",
    "مناقب",
    "ذم",
    "حكم",
    "أحكام",
    "آداب",
    "ثبوت",
    "صفة",
    "مشروعية",
    "وجوب",
    "تحريم",
    "حرمة",
    "عقوبة",
    "فوائد",
    "أوجه",
    "فتنة",
];
/// Openings of one meaning: «فضل القرآن» names «فضائل القرآن».
const SISTERS: [(&str, &str); 3] = [("فضائل", "فضل"), ("فضيلة", "فضل"), ("أحكام", "حكم")];
/// Titles that mean another thing in the tree than the words do to who types them, read one by one: a term of the
/// hadith science or of the law («الحسن», «الحجر»), or an aspect of a namesake («مشروعية الحمى»: the land, not fever).
const OTHER_SENSE: [&str; 40] = [
    "الحسن",
    "الصحيح",
    "الضعيف",
    "المنكر",
    "المرسل",
    "الموقوف",
    "الحاكم",
    "السماع",
    "الحجر",
    "الحمى",
    "مشروعية الحمى",
    "الريح",
    "الجلالة",
    "الصرف",
    "النوم",
    "الدم",
    "ما جاء في الخلق",
    "الشعر",
    "حكم الشعر",
    "الحجب",
    "المشاهد",
    "ما جاء في العرافة",
    "صالح",
    "البيان",
    "الندب",
    "آداب الإجابة",
    "آداب الدين",
    "حكم العمرى",
    "فتنة علي",
    "حكم التدبير",
    "حكم الكتابة",
    "مشروعية الكتابة",
    "مشروعية اليمين",
    "حكم اليمين",
    "أحكام الهدي",
    "حكم الاستخلاف",
    "فضل الرمي",
    "أحكام الحمام",
    "آداب الدعوة",
    "حكم الرقبى",
];

/// Words that say nothing of a topic, not looked for in the titles near a phrase.
const COMMON: [&str; 16] = [
    "تحت",
    "فوق",
    "على",
    "إلى",
    "عند",
    "عنده",
    "بعد",
    "قبل",
    "حتى",
    "إذا",
    "كان",
    "الذي",
    "التي",
    "هذا",
    "هذه",
    "أحدكم",
];

/// Words with another sense in the titles than in the sayings they are looked for in: «حب الوطن من الإيمان» is not of
/// «تأثير الوطن في الصلاة», nor «الدين المعاملة» of «معاملة الأسرى». As words in no title.
const ELSEWHERE: [&str; 2] = ["الوطن", "المعاملة"];

/// A topic offered.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
#[schema(as = TopicOffer)]
pub struct Offer {
    pub id: i64,
    pub title: String,
    /// the titles above it, from the top of the tree
    pub path: Vec<String>,
    /// its texts in the books searched, those of the topics under it included: what a search of it finds
    pub count: usize,
    /// it is only near what was typed, which is in no text; else the words name it
    pub near: bool,
}

/// A word as titles are compared: its key, and its letters as typed (for the hamza).
#[derive(Debug, Clone)]
struct Word {
    key: String,
    letters: String,
}

const MARKS: std::ops::RangeInclusive<char> = '\u{064B}'..='\u{0655}';

/// Without the vowel signs and the tatweel.
fn bare(text: &str) -> String {
    text.chars()
        .filter(|c| !MARKS.contains(c) && !matches!(c, '\u{0640}' | '\u{0670}'))
        .collect()
}

/// The word without the article («الوالدين», «والصلاة»), when two letters are left.
fn no_article(word: &str) -> String {
    let (and, rest) = match word.strip_prefix('و') {
        Some(rest) if rest.starts_with("ال") => ("و", rest),
        _ => ("", word),
    };
    match rest.strip_prefix("ال") {
        Some(r) if r.chars().count() >= 2 => format!("{and}{r}"),
        _ => word.to_owned(),
    }
}

/// The key a word is compared by. «على» is not «علي», and «الله» keeps its article.
fn key(word: &str) -> String {
    if word == "على" {
        return word.to_owned();
    }
    let folded: String = word
        .chars()
        .filter_map(|c| match c {
            'أ' | 'إ' | 'آ' | 'ٱ' => Some('ا'),
            'ى' | 'ئ' => Some('ي'),
            'ة' => Some('ه'),
            'ؤ' => Some('و'),
            'ء' => None,
            c => Some(c),
        })
        .collect();
    if folded == "الله" {
        return folded;
    }
    match no_article(&folded) {
        w if w == "صوم" => "صيام".to_owned(),
        w => w,
    }
}

fn words(text: &str) -> Vec<Word> {
    bare(text)
        .split(|c: char| !c.is_alphanumeric())
        .map(|w| Word {
            key: key(w),
            letters: no_article(w),
        })
        .filter(|w| !w.key.is_empty())
        .collect()
}

fn joined(words: &[Word]) -> String {
    let keys: Vec<&str> = words.iter().map(|w| w.key.as_str()).collect();
    keys.join(" ")
}

/// The words after an opening of `openings` (each folded as they are), when more follows it.
fn after<'a>(words: &'a [Word], openings: &[Vec<String>]) -> Option<(usize, &'a [Word])> {
    openings.iter().enumerate().find_map(|(i, o)| {
        let opens = words.len() > o.len() && words.iter().zip(o).all(|(w, k)| w.key == *k);
        opens.then(|| (i, &words[o.len()..]))
    })
}

fn keys_of(titles: &[&str]) -> Vec<Vec<String>> {
    titles
        .iter()
        .map(|t| words(t).into_iter().map(|w| w.key).collect())
        .collect()
}

/// Whether no word of the one has another hamza than the same word of the other: «الإيمان» and «الأيمان» differ, a
/// bare alef typed is any.
fn same_hamza(typed: &[Word], title: &[Word]) -> bool {
    let hamza = |c: char| matches!(c, 'أ' | 'إ' | 'آ');
    typed.iter().all(|a| {
        title.iter().filter(|b| b.key == a.key).all(|b| {
            a.letters.chars().count() != b.letters.chars().count()
                || a.letters
                    .chars()
                    .zip(b.letters.chars())
                    .all(|(x, y)| x == y || !hamza(x) || !hamza(y))
        })
    })
}

/// A title without its gloss: «علامات الساعة (الصغرى)».
fn no_gloss(title: &str) -> String {
    let mut depth = 0_u32;
    title
        .chars()
        .filter(|c| match c {
            '(' | '[' => {
                depth += 1;
                false
            }
            ')' | ']' => {
                depth = depth.saturating_sub(1);
                false
            }
            _ => depth == 0,
        })
        .collect()
}

/// Whether a title writes «القرآن» with a plain alef: such topics are doubles of the well written ones, of few texts.
fn plain_quran(title: &str) -> bool {
    bare(title).split(|c: char| !c.is_alphanumeric()).any(|w| {
        let w = w.strip_prefix(['و', 'ب', 'ك', 'ل']).unwrap_or(w);
        matches!(w, "قران" | "القران")
    })
}

/// A word as the titles near a phrase are looked for: without the article and what is joined before it («بالنظافة»).
fn near_stem(word: &str) -> String {
    let w = fold(word);
    let mut rest = w.strip_prefix(['و', 'ف']).unwrap_or(&w);
    let cut = |r: &str| -> Option<String> {
        let of = r.strip_prefix(['ب', 'ك']).unwrap_or(r);
        [
            of.strip_prefix("ال"),
            r.strip_prefix("ال"),
            r.strip_prefix("لل"),
        ]
        .into_iter()
        .flatten()
        .find(|x| x.chars().count() >= 2)
        .map(str::to_owned)
    };
    if let Some(found) = cut(rest) {
        return found;
    }
    rest = &w;
    cut(rest).unwrap_or(w)
}

fn near_stems(text: &str) -> Vec<String> {
    text.split(|c: char| !(c.is_alphanumeric() || MARKS.contains(&c) || c == '\u{0670}'))
        .map(near_stem)
        .filter(|w| w.chars().count() > 2)
        .collect()
}

struct Topic {
    title: String,
    parent: i64,
    /// the words of its title that the topics near a phrase are looked for by
    length: usize,
    /// its own texts in `TopicIndex::hits`
    hits: std::ops::Range<usize>,
}

/// The titles of the topic tree by their words, and the texts of each topic: read once, with the search index.
pub struct TopicIndex {
    topics: HashMap<i64, Topic>,
    children: HashMap<i64, Vec<i64>>,
    /// the root of the tree («الحديث الشريف»), no topic
    root: Option<i64>,
    /// node ids, by topic
    hits: Vec<i64>,
    named: HashMap<String, Vec<i64>>,
    /// by the words after the opening, the place of the opening in [`OPENINGS`]
    aspects: HashMap<String, Vec<(usize, i64)>>,
    /// by each word of their titles ([`near_stems`])
    with_word: HashMap<String, Vec<i64>>,
    leads: Vec<Vec<String>>,
    openings: Vec<Vec<String>>,
    common: HashSet<String>,
    elsewhere: HashSet<String>,
}

impl TopicIndex {
    /// Reads the topics and their texts.
    ///
    /// # Errors
    /// [`rusqlite::Error`] when reading fails.
    pub fn read(conn: &Connection) -> rusqlite::Result<Self> {
        let mut own: HashMap<i64, std::ops::Range<usize>> = HashMap::new();
        let mut hits = Vec::new();
        let mut stmt = conn.prepare(
            "SELECT subject_id, node_id FROM subject_hit
             WHERE subject_id IS NOT NULL AND node_id IS NOT NULL ORDER BY subject_id, node_id",
        )?;
        let mut rows = stmt.query([])?;
        while let Some(r) = rows.next()? {
            let at = hits.len();
            own.entry(r.get(0)?).or_insert(at..at).end = at + 1;
            hits.push(r.get(1)?);
        }
        let mut index = Self {
            topics: HashMap::new(),
            children: HashMap::new(),
            root: None,
            hits,
            named: HashMap::new(),
            aspects: HashMap::new(),
            with_word: HashMap::new(),
            leads: keys_of(&LEADS),
            openings: keys_of(&OPENINGS),
            common: COMMON.iter().map(|w| near_stem(w)).collect(),
            elsewhere: ELSEWHERE.iter().map(|w| near_stem(w)).collect(),
        };
        let traits = keys_of(&TRAITS);
        let rows = subjects(conn)?;
        let mut tops = rows.iter().filter(|r| r.2 == 0);
        if let (Some(only), None) = (tops.next(), tops.next()) {
            index.root = Some(only.0);
        }
        for (id, title, parent) in rows {
            let title = title.unwrap_or_default().trim().to_owned();
            index.children.entry(parent).or_default().push(id);
            if Some(id) != index.root
                && !OTHER_SENSE.contains(&title.as_str())
                && !plain_quran(&title)
            {
                index.name(id, &title, &traits);
            }
            let mut stems = near_stems(&title);
            let length = stems.len();
            stems.sort_unstable();
            stems.dedup();
            if Some(id) != index.root {
                for w in stems {
                    index.with_word.entry(w).or_default().push(id);
                }
            }
            let hits = own.remove(&id).unwrap_or_default();
            index.topics.insert(
                id,
                Topic {
                    title,
                    parent,
                    length,
                    hits,
                },
            );
        }
        Ok(index)
    }

    /// Keeps the names of a topic, with its gloss and without it.
    fn name(&mut self, id: i64, title: &str, traits: &[Vec<String>]) {
        let mut forms = vec![words(title), words(&no_gloss(title))];
        forms.dedup_by_key(|w| joined(w));
        for w in forms.iter().filter(|w| !w.is_empty()) {
            let cut = after(w, &self.leads).map_or(w.as_slice(), |(_, rest)| rest);
            let cut = after(cut, traits).map_or(cut, |(_, rest)| rest);
            self.named.entry(joined(cut)).or_default().push(id);
            if let Some((opening, rest)) = after(w, &self.openings) {
                let of = self.aspects.entry(joined(rest)).or_default();
                of.push((opening, id));
            }
        }
    }

    /// What was typed without what only opens it («أحاديث عن الصبر»).
    fn what<'a>(&self, typed: &'a [Word]) -> &'a [Word] {
        after(typed, &self.leads).map_or(typed, |(_, rest)| rest)
    }

    fn has_its_hamza(&self, typed: &[Word], id: i64) -> bool {
        let title = self.topics.get(&id).map(|t| words(&t.title));
        title.is_some_and(|t| same_hamza(typed, &t))
    }

    /// The topics that what was typed names, else those of its aspects.
    fn matches(&self, typed: &str) -> Vec<i64> {
        let all = words(typed);
        let w = self.what(&all);
        let fits = |id: &i64| self.has_its_hamza(w, *id);
        let named = self.named.get(&joined(w)).into_iter().flatten().copied();
        let named: Vec<i64> = named.filter(fits).collect();
        if !named.is_empty() {
            return named;
        }
        let of = |rest: &[Word]| self.aspects.get(&joined(rest)).into_iter().flatten();
        let aspects: Vec<i64> = of(w).map(|&(_, id)| id).filter(fits).collect();
        if !aspects.is_empty() {
            return aspects;
        }
        // an opening typed is its sister too
        let sister = |i: usize| {
            let o = OPENINGS[i];
            SISTERS.iter().find(|(a, _)| *a == o).map_or(o, |(_, b)| *b)
        };
        after(w, &self.openings).map_or_else(Vec::new, |(opening, rest)| {
            of(rest)
                .filter(|(o, _)| sister(*o) == sister(opening))
                .map(|&(_, id)| id)
                .filter(fits)
                .collect()
        })
    }

    /// The texts of a topic and of the topics under it, ascending.
    fn texts(&self, id: i64) -> Vec<i64> {
        let mut seen = HashSet::new();
        let mut next = vec![id];
        let mut out = Vec::new();
        while let Some(i) = next.pop() {
            if !seen.insert(i) {
                continue;
            }
            if let Some(t) = self.topics.get(&i) {
                out.extend_from_slice(&self.hits[t.hits.clone()]);
            }
            next.extend(self.children.get(&i).into_iter().flatten());
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    /// The titles above a topic, from the top of the tree.
    fn path(&self, id: i64) -> Vec<String> {
        let mut path = Vec::new();
        let mut at = self.topics.get(&id).map_or(0, |t| t.parent);
        while Some(at) != self.root
            && path.len() < 32
            && let Some(t) = self.topics.get(&at)
        {
            path.push(t.title.clone());
            at = t.parent;
        }
        path.reverse();
        path
    }

    fn offer(&self, id: i64, count: usize, near: bool) -> Option<Offer> {
        Some(Offer {
            id,
            title: self.topics.get(&id)?.title.clone(),
            path: self.path(id),
            count,
            near,
        })
    }

    /// The topics that what was typed names, the one with the most texts first; `count` gives how many of a topic's
    /// texts a search of it finds. One with less than a tenth of the first's is left out.
    #[must_use]
    pub fn named(&self, typed: &str, count: impl Fn(&[i64]) -> usize) -> Vec<Offer> {
        let mut ids = self.matches(typed);
        ids.sort_unstable();
        ids.dedup();
        let mut found: Vec<(i64, usize)> = ids
            .into_iter()
            .filter_map(|id| Some((id, self.found(id, &count)?)))
            .collect();
        found.sort_by_key(|&(id, n)| (Reverse(n), id));
        let least = found.first().map_or(0, |f| f.1);
        found
            .into_iter()
            .filter(|f| f.1 * 10 >= least)
            .take(MOST)
            .filter_map(|(id, n)| self.offer(id, n, false))
            .collect()
    }

    /// The topics near a phrase that is in no text: those whose titles have all its words; when there are none, its
    /// rarest word or two of its words. The ones with the rarer words first, then the shorter titles. Words of two
    /// letters («من») are not looked for.
    #[must_use]
    pub fn near(&self, typed: &str, count: impl Fn(&[i64]) -> usize) -> Vec<Offer> {
        let all = words(typed);
        let typed = self.what(&all);
        let letters: Vec<&str> = typed.iter().map(|w| w.letters.as_str()).collect();
        let mut asked = near_stems(&letters.join(" "));
        asked.retain(|w| !self.common.contains(w));
        asked.sort_unstable();
        asked.dedup();
        let with: Vec<&[i64]> = asked
            .iter()
            .map(|w| {
                let known = self
                    .with_word
                    .get(w)
                    .filter(|_| !self.elsewhere.contains(w));
                known.map_or(&[][..], Vec::as_slice)
            })
            .collect();
        // a word in no title is the rarest of all: then only a title with two of them is near
        let rarest = with.iter().map(|ids| ids.len()).min().unwrap_or(0);
        #[allow(clippy::cast_precision_loss)]
        let weight = |titles: usize| (self.topics.len() as f64 / titles as f64 + 1.0).ln();
        // the words each has, whether the rarest is one of them, and how rare they are together
        let mut has: HashMap<i64, (usize, bool, f64)> = HashMap::new();
        for ids in &with {
            for id in *ids {
                let h = has.entry(*id).or_default();
                h.0 += 1;
                h.1 |= ids.len() == rarest;
                h.2 += weight(ids.len());
            }
        }
        let mut found: Vec<(i64, usize, f64, usize)> = has
            .into_iter()
            .filter(|(_, (words, rare, _))| *words > 1 || *rare)
            .filter(|(id, _)| self.has_its_hamza(typed, *id))
            .map(|(id, (words, _, score))| (id, words, score, self.length(id)))
            .collect();
        found.sort_by(|a, b| b.2.total_cmp(&a.2).then(a.3.cmp(&b.3)).then(a.0.cmp(&b.0)));
        let offers = |least: usize| -> Vec<Offer> {
            let fit = found.iter().filter(|f| f.1 >= least);
            fit.filter_map(|&(id, ..)| self.offer(id, self.found(id, &count)?, true))
                .take(MOST)
                .collect()
        };
        let whole = offers(asked.len().max(2));
        if whole.is_empty() { offers(1) } else { whole }
    }

    fn length(&self, id: i64) -> usize {
        self.topics.get(&id).map_or(0, |t| t.length)
    }

    /// How many texts of a topic a search of it finds; none for one of few texts, which is not offered.
    fn found(&self, id: i64, count: impl Fn(&[i64]) -> usize) -> Option<usize> {
        let texts = self.texts(id);
        (texts.len() >= LEAST_TEXTS)
            .then(|| count(&texts))
            .filter(|&n| n > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tree of the tests: each topic with as many texts as said, from its own first one.
    fn index(topics: &[(i64, &str, i64, i64)]) -> TopicIndex {
        let conn = Connection::open_in_memory().unwrap();
        crate::schema::Schema::load().create(&conn).unwrap();
        conn.execute(
            "INSERT INTO subject (id, title, parent_id) VALUES (1, 'الحديث الشريف', 0)",
            [],
        )
        .unwrap();
        for &(id, title, parent, texts) in topics {
            conn.execute(
                "INSERT INTO subject (id, title, parent_id) VALUES (?1, ?2, ?3)",
                (id, title, parent),
            )
            .unwrap();
            for n in 0..texts {
                conn.execute(
                    "INSERT INTO subject_hit (subject_id, node_id) VALUES (?1, ?2)",
                    (id, id * 1000 + n),
                )
                .unwrap();
            }
        }
        TopicIndex::read(&conn).unwrap()
    }

    fn named(index: &TopicIndex, typed: &str) -> Vec<(i64, usize)> {
        let offers = index.named(typed, <[i64]>::len);
        offers.iter().map(|o| (o.id, o.count)).collect()
    }

    #[test]
    fn a_title_typed_is_named_with_the_texts_of_the_topics_under_it() {
        let t = index(&[
            (2, "الأخلاق", 1, 0),
            (3, "بِرُّ الْوَالِدَيْنِ ", 2, 12),
            (4, "بر الأم", 3, 5),
        ]);
        let offers = t.named("بر الوالدين", <[i64]>::len);
        let expected = Offer {
            id: 3,
            title: "بِرُّ الْوَالِدَيْنِ".into(),
            path: vec!["الأخلاق".into()],
            count: 17,
            near: false,
        };
        assert_eq!(offers, [expected]);
        // the article, what opens a chapter and the vowel signs make no difference
        assert_eq!(named(&t, "بَابُ بِرِّ الوالدين"), [(3, 17)]);
        // the words in another order, more words or fewer name nothing
        for typed in ["الوالدين بر", "من بر الوالدين", "بر", "الوالدين", "", "باب"]
        {
            assert_eq!(named(&t, typed), [], "{typed}");
        }
    }

    #[test]
    fn the_root_and_a_topic_of_few_texts_are_not_offered() {
        let t = index(&[(2, "السواك", 1, 9), (3, "الوضوء", 1, 10)]);
        assert_eq!(named(&t, "الحديث الشريف"), []);
        assert_eq!(named(&t, "السواك"), []);
        assert_eq!(named(&t, "الوضوء"), [(3, 10)]);
        // nor one with none in the books searched
        assert_eq!(t.named("الوضوء", |_| 0), []);
        assert_eq!(t.named("الوضوء", |_| 1)[0].count, 1);
    }

    #[test]
    fn the_aspects_of_a_topic_are_offered_when_none_has_its_name() {
        let t = index(&[
            (2, "النهي عن الغضب", 1, 20),
            (3, "فضائل القرآن", 1, 30),
            (4, "الحج", 1, 40),
            (5, "فضل الحج", 1, 25),
            (6, "علاج الغضب", 1, 50),
        ]);
        assert_eq!(named(&t, "الغضب"), [(2, 20)]);
        assert_eq!(named(&t, "الحج"), [(4, 40)]);
        assert_eq!(named(&t, "فضل الحج"), [(5, 25)]);
        // «فضل» is «فضائل», no other opening is
        assert_eq!(named(&t, "فضل القرآن"), [(3, 30)]);
        assert_eq!(named(&t, "آداب القرآن"), []);
    }

    #[test]
    fn a_hamza_typed_is_no_other_one_and_a_bare_alef_is_any() {
        let t = index(&[
            (2, "الإيمان", 1, 20),
            (3, "الأيمان", 1, 30),
            (4, "علي", 1, 10),
        ]);
        assert_eq!(named(&t, "الإيمان"), [(2, 20)]);
        assert_eq!(named(&t, "الأيمان"), [(3, 30)]);
        assert_eq!(named(&t, "الايمان"), [(3, 30), (2, 20)]);
        assert_eq!(named(&t, "على"), []);
    }

    #[test]
    fn the_most_texts_come_first_and_a_far_smaller_one_is_left_out() {
        let t = index(&[
            (2, "العلم", 1, 200),
            (3, "العلم", 1, 19),
            (4, "كتاب العلم", 1, 21),
            (5, "الجهاد (المغازي)", 1, 10),
            (6, "الحسن", 1, 90),
            (7, "فضائل القران", 1, 90),
        ]);
        assert_eq!(named(&t, "العلم"), [(2, 200), (4, 21)]);
        assert_eq!(named(&t, "الجهاد"), [(5, 10)]);
        // another sense than the word's, and a double of «القرآن»
        assert_eq!(named(&t, "الحسن"), []);
        assert_eq!(named(&t, "فضائل القرآن"), []);
    }

    #[test]
    fn near_topics_have_the_rarest_word_typed_not_a_common_one_alone() {
        let t = index(&[
            (2, "الإيمان", 1, 19),
            (3, "شعب من الإيمان", 1, 19),
            (4, "الحث على نظافة البيوت والأفنية", 1, 19),
            (5, "الاهتمام بالنظافة", 1, 13),
            (6, "فضل الإيمان", 1, 19),
            (7, "من كذب", 1, 19),
            (8, "آداب عامة في الطعام", 1, 19),
            (9, "طعام الجن", 1, 19),
            (10, "آداب الطعام والشراب", 1, 9),
            (11, "إقدام الرجل على الكفار", 1, 19),
            (12, "فوائد في الأحاديث", 1, 19),
        ]);
        let near = |typed: &str| -> Vec<(i64, bool)> {
            let offers = t.near(typed, <[i64]>::len);
            offers.iter().map(|o| (o.id, o.near)).collect()
        };
        assert_eq!(near("النظافة من الايمان"), [(5, true), (4, true)]);
        // a title with all the words leaves the others out
        assert_eq!(near("آداب الطعام"), [(8, true)]);
        // another hamza is another word, what opens a question none
        assert_eq!(near("إقدام"), [(11, true)]);
        assert_eq!(near("أقدام"), []);
        assert_eq!(near("أحاديث عن النظافة"), [(5, true), (4, true)]);
        // the rarest is in no title: a common word alone is not near
        assert_eq!(near("زخرفة من الإيمان"), []);
        assert_eq!(near("من"), []);
    }
}
