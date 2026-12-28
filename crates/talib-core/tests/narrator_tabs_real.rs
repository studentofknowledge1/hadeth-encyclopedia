//! Tabs of the narrator screen on the real `content.db` (TALIB_CONTENT_DB):
//! al-A'mash's biography entries («ترجمته في الكتب») in the
//! order of their authors' death with their part and page; his name forms («صور الورود») one per form with
//! their counts summed; the teachers' and students' lists («الشيوخ», «التلاميذ») with the الشهرة, الكنية
//! and الطبقة of each row, and the forms of transmission of a pair; the journey's cities
//! and date of «الترجمة» («بلد الرحلة» and «تاريخ الرحلة»).
//! Ignored by default: `cargo test -p talib-core --release --test narrator_tabs_real -- --ignored --nocapture`.

use std::path::Path;

use talib_core::catalog::{self, Args, Value};
use talib_core::narrators::{
    biography_entries, forms_from, hadiths_from, name_forms_summed, narrator,
};
use talib_core::not_names;

/// An entry as the tests read it: (book, part, page, the author's death).
type Seen<'a> = (&'a str, Option<i64>, Option<i64>, Option<i64>);

fn open() -> rusqlite::Connection {
    let path = std::env::var("TALIB_CONTENT_DB").expect("TALIB_CONTENT_DB");
    talib_core::content::ContentDb::open(Path::new(&path))
        .unwrap()
        .into_connection()
}

#[test]
#[ignore = "needs a content.db"]
fn al_amashs_biography_entries_come_by_their_authors_death() {
    let conn = open();
    let entries = biography_entries(&conn, 2638).unwrap();
    let seen: Vec<Seen<'_>> = entries
        .iter()
        .map(|e| {
            (
                e.source.book_title.as_deref().unwrap(),
                e.source.part,
                e.source.page,
                e.author_death_year,
            )
        })
        .collect();
    // the fourteen, «الجرح والتعديل» part 4, page 146 first
    assert_eq!(
        seen,
        [
            ("الجرح والتعديل لابن أبي حاتم", Some(4), Some(146), Some(327)),
            ("الثقات", Some(4), Some(302), Some(354)),
            ("الكامل في الضعفاء", Some(1), Some(146), Some(365)),
            ("تاريخ بغداد", Some(10), Some(5), Some(463)),
            ("تهذيب الكمال", Some(12), Some(76), Some(742)),
            (
                "الكاشف في معرفة من له رواية في الكتب الستة",
                Some(2),
                Some(535),
                Some(748)
            ),
            ("تاريخ الإسلام", Some(3), Some(883), Some(748)),
            ("سير أعلام النبلاء", Some(6), Some(226), Some(748)),
            ("إكمال تهذيب الكمال", Some(6), Some(90), Some(762)),
            ("تحفة التحصيل في المراسيل", Some(1), Some(168), Some(826)),
            ("تهذيب التهذيب", Some(2), Some(109), Some(852)),
            ("تقريب التهذيب", Some(1), Some(414), Some(852)),
            ("لسان الميزان", Some(9), Some(318), Some(852)),
            ("تعريف أهل التقديس", Some(1), Some(118), Some(852)),
        ]
    );
    // each entry opens at its node, the whole node (no passage), and has its text
    assert_eq!(entries[0].source.node_id, 695_572);
    assert!(entries.iter().all(
        |e| e.source.link_ids.is_empty() && e.content.as_deref().is_some_and(|c| !c.is_empty())
    ));
}

#[test]
#[ignore = "needs a content.db"]
fn every_biography_entry_is_read_in_its_authors_order_with_the_books_with_no_year_last() {
    let conn = open();
    let narrators: Vec<i64> = conn
        .prepare("SELECT DISTINCT narrator_id FROM narrator_biography_source")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    let mut entries = 0usize;
    for id in &narrators {
        let got = biography_entries(&conn, *id).unwrap();
        // years ascending, none last; the same year by node
        let keys: Vec<(bool, i64, i64)> = got
            .iter()
            .map(|e| {
                (
                    e.author_death_year.is_none(),
                    e.author_death_year.unwrap_or(0),
                    e.source.node_id,
                )
            })
            .collect();
        assert!(keys.windows(2).all(|w| w[0] < w[1]), "{id}: {keys:?}");
        entries += got.len();
    }
    let sources: i64 = conn
        .query_row(
            "SELECT count(*) FROM narrator_biography_source s JOIN node n ON n.id = s.service_node_id",
            [],
            |r| r.get(0),
        )
        .unwrap();
    // every source whose node exists is an entry (3 of 92,095 rows name a missing node)
    assert_eq!(i64::try_from(entries).unwrap(), sources);
    println!("{} narrators, {entries} entries", narrators.len());
}

#[test]
#[ignore = "needs a content.db"]
fn al_amashs_name_forms_are_sixteen_summed() {
    let conn = open();
    let forms = name_forms_summed(&conn, 2638).unwrap();
    let seen: Vec<(&str, i64)> = forms
        .iter()
        .map(|f| (f.text.as_deref().unwrap(), f.frequency))
        .collect();
    // 16 forms («الأعمش» 10,718, of 4 rows, 10,537, 173, 7 and 1), the most
    // frequent first, a tie by the form's id
    assert_eq!(
        seen,
        [
            ("الأعمش", 10_718),
            ("سليمان", 563),
            ("سليمان الأعمش", 196),
            ("سليمان بن مهران", 30),
            ("سليمان يعني الأعمش", 23),
            ("سليمان وهو الأعمش", 15),
            ("سليمان بن مهران الأعمش", 6),
            ("سليمان هو الأعمش", 5),
            ("أبو محمد", 3),
            ("الأعمش سليمان", 3),
            ("الأشعث", 1),
            ("الأعمش المعنى", 1),
            ("سليمان أي الأعمش", 1),
            ("سليمان الكاهلي", 1),
            ("سليمان الكاهلي الأعمش", 1),
            ("سليمان بن مهران وهو الأعمش", 1),
        ]
    );
    let shapes: Vec<(&str, i64)> = forms[0]
        .shapes
        .iter()
        .map(|s| (s.shape.as_deref().unwrap(), s.frequency))
        .collect();
    assert_eq!(
        shapes,
        [
            ("الأعمش", 10_537),
            ("والأعمش", 173),
            ("للأعمش", 7),
            ("الأعمش ح", 1)
        ]
    );
}

#[test]
#[ignore = "needs a content.db"]
fn every_narrators_forms_sum_his_rows_each_form_once() {
    let conn = open();
    let narrators: Vec<(i64, i64, i64)> = conn
        .prepare(
            "SELECT narrator_id, count(DISTINCT form_text_id), sum(frequency) FROM narrator_name_form
             GROUP BY narrator_id",
        )
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    let mut forms = 0usize;
    for (id, count, total) in &narrators {
        let got = name_forms_summed(&conn, *id).unwrap();
        assert_eq!(i64::try_from(got.len()).unwrap(), *count, "{id}");
        // the data's count, without the common words it takes for his name
        let no_name = not_names::places()
            .filter(|p| p.0 == "راوي" && p.1 == *id)
            .count();
        assert_eq!(
            got.iter().map(|f| f.frequency).sum::<i64>(),
            *total - i64::try_from(no_name).unwrap(),
            "{id}"
        );
        assert!(
            got.iter()
                .all(|f| f.shapes.iter().map(|s| s.frequency).sum::<i64>() == f.frequency),
            "{id}"
        );
        assert!(
            got.windows(2).all(|w| w[0].frequency >= w[1].frequency),
            "{id}"
        );
        forms += got.len();
    }
    println!("{} narrators, {forms} forms", narrators.len());
}

/// A teacher-or-student view's rows: (id, شهرة, كنية, طبقة, count), the view's columns 0, 2, 3, 5 and 6.
type PersonRow = (
    i64,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<i64>,
);

fn people(conn: &rusqlite::Connection, view: &str, id: i64) -> Vec<PersonRow> {
    let text = |v: &Value| match v {
        Value::Text(t) => Some(t.clone()),
        _ => None,
    };
    let int = |v: &Value| match v {
        Value::Int(i) => Some(*i),
        _ => None,
    };
    let args = Args {
        p1: Some(id),
        limit: Some(2000),
        ..Args::default()
    };
    catalog::view(conn, view, &args)
        .unwrap()
        .unwrap()
        .rows
        .iter()
        .map(|r| {
            (
                int(&r[0]).unwrap(),
                text(&r[2]),
                text(&r[3]),
                text(&r[5]),
                int(&r[6]),
            )
        })
        .collect()
}

#[test]
#[ignore = "needs a content.db"]
fn the_teachers_and_students_rows_carry_their_shuhra_kunya_and_tabaqa_and_their_counts() {
    let conn = open();
    // the counts: Adam 43 / 53, al-A'mash 284 / 309, Shu'ba 510 / 311
    for (id, teachers, students) in [(3, 43, 53), (2638, 284, 309), (2779, 510, 311)] {
        let t = people(&conn, "RawiShyoukhSP", id);
        let s = people(&conn, "RawiTalamizSP", id);
        assert_eq!((t.len(), s.len()), (teachers, students), "{id}");
        // every row's three fields are the narrator's own, and its count the pair's
        for (list, rows) in [("teachers", &t), ("students", &s)] {
            for (other, fame, kunya, tabaqa, count) in rows.iter() {
                let (student, teacher) = if list == "teachers" {
                    (id, *other)
                } else {
                    (*other, id)
                };
                let want: PersonRow = conn
                    .query_row(
                        "SELECT n.id, n.fame_name, n.kunya, n.tabaqa, l.hadiths_count FROM narrator n
                         JOIN narrator_teacher l ON l.student_id = ?1 AND l.teacher_id = ?2 WHERE n.id = ?3",
                        [student, teacher, *other],
                        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
                    )
                    .unwrap();
                assert_eq!(
                    (*other, fame.clone(), kunya.clone(), tabaqa.clone(), *count),
                    want,
                    "{id} {list}"
                );
            }
        }
    }
    let find = |rows: &[PersonRow], id: i64| rows.iter().find(|r| r.0 == id).cloned().unwrap();
    let s = |v: &str| Some(v.to_owned());
    // al-A'mash's teacher ذكوان السمان: «الزيات», «أبو صالح», the third
    assert_eq!(
        find(&people(&conn, "RawiShyoukhSP", 2638), 1906),
        (1906, s("الزيات"), s("أبو صالح"), s("الثالثة"), Some(1351))
    );
    // Adam's teachers شعبة (no شهرة) and ابن أبي ذئب
    let adams = people(&conn, "RawiShyoukhSP", 3);
    assert_eq!(
        find(&adams, 2779),
        (2779, s(""), s("أبو بسطام"), s("السابعة"), Some(404))
    );
    assert_eq!(
        find(&adams, 5712),
        (
            5712,
            s("ابن أبي ذئب"),
            s("أبو الحارث"),
            s("السابعة"),
            Some(57)
        )
    );
}

#[test]
#[ignore = "needs a content.db"]
fn al_amashs_forms_from_ibrahim_and_every_links_forms_hold_its_hadiths() {
    let conn = open();
    // al-A'mash from إبراهيم النخعي (128), his biggest teacher: 2,020 hadiths, «عن» in 1,880 of them
    let forms = forms_from(&conn, 2638, 128).unwrap();
    let top: Vec<_> = forms
        .iter()
        .take(4)
        .map(|f| (f.name.as_deref().unwrap(), f.hadith_ids.len()))
        .collect();
    assert_eq!(
        top,
        [("عن", 1880), ("حدثني", 23), ("سمعت", 20), ("حدثنا", 19)]
    );
    assert_eq!(forms.len(), 25);
    // the links domain_real checks (the 300 heaviest and every fiftieth): the forms' hadiths together are the link's,
    // each form's ascending and each once, the most hadiths first
    let links: Vec<(i64, i64)> = conn
        .prepare(
            "SELECT student_id, teacher_id FROM narrator_teacher
             WHERE rowid % 50 = 0 OR rowid IN (SELECT rowid FROM narrator_teacher ORDER BY hadiths_count DESC LIMIT 300)",
        )
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert!(links.len() > 3000);
    let (mut several, mut none) = (0usize, 0usize);
    for (student, teacher) in &links {
        let forms = forms_from(&conn, *student, *teacher).unwrap();
        let mut all: Vec<i64> = forms.iter().flat_map(|f| f.hadith_ids.clone()).collect();
        let listed = all.len();
        all.sort_unstable();
        all.dedup();
        assert_eq!(
            all,
            hadiths_from(&conn, *student, *teacher).unwrap(),
            "{student} from {teacher}"
        );
        assert!(
            forms
                .iter()
                .all(|f| f.hadith_ids.windows(2).all(|w| w[0] < w[1]))
        );
        assert!(
            forms
                .windows(2)
                .all(|w| w[0].hadith_ids.len() >= w[1].hadith_ids.len())
        );
        several += listed - all.len();
        none += forms.iter().filter(|f| f.form_id.is_none()).count();
    }
    println!(
        "{} links: {several} hadiths under more than one form, {none} links with chains of no form",
        links.len()
    );
}

/// A field of the record as an HTML page shows it: its runs of white space one.
fn as_shown(v: Option<&str>) -> String {
    v.unwrap_or_default()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
#[ignore = "needs a content.db"]
fn the_journeys_cities_and_date_are_the_records() {
    let conn = open();
    // (narrator, «بلد الرحلة», «تاريخ الرحلة») as the record writes them
    let cards = [
        (3, "الكوفة , والبصرة , والحجاز , ومصر , والشام", ""),
        (
            425,
            "الشام , مصر , العراق , الحجاز , نيسابور",
            "ورد نيسابور سنة إحدى وأربعين ومائتين",
        ),
        (
            484,
            "الكوفة , البصرة , مكة , المدينة , اليمن , الشام , الجزيرة , طرسوس",
            "الكوفة 183 هـ , والبصرة 186 هـ و190 هـ و 194 هـ و200 هـ , وسمع من علي بن هاشم 179 هـ ، \
             ومكة 187 هـ و 191 هـ و 196 هـ ، وأقام عند عبد الرزاق 199 هـ",
        ),
    ];
    for (id, city, date) in cards {
        let n = narrator(&conn, id).unwrap().unwrap();
        assert_eq!(as_shown(n.journey_city.as_deref()), city, "{id}");
        assert_eq!(as_shown(n.journey_date.as_deref()), date, "{id}");
    }
    // the data's shapes: empty strings for none (never null, «0» or white space only), 2,067 cities and 283 dates, 4
    // dates with no city
    let count = |sql: &str| -> i64 { conn.query_row(sql, [], |r| r.get(0)).unwrap() };
    assert_eq!(
        count("SELECT count(*) FROM narrator WHERE journey_city IS NULL OR journey_date IS NULL"),
        0
    );
    assert_eq!(
        count("SELECT count(*) FROM narrator WHERE journey_city <> ''"),
        2067
    );
    assert_eq!(
        count("SELECT count(*) FROM narrator WHERE journey_date <> ''"),
        283
    );
    assert_eq!(
        count("SELECT count(*) FROM narrator WHERE journey_date <> '' AND journey_city = ''"),
        4
    );
    let blank = "trim(%, ' ' || char(9) || char(10) || char(13))";
    for col in ["journey_city", "journey_date"] {
        let trimmed = blank.replace('%', col);
        assert_eq!(
            count(&format!(
                "SELECT count(*) FROM narrator WHERE {col} <> '' AND {trimmed} IN ('', '0', '-', '.')"
            )),
            0,
            "{col}"
        );
    }
}
