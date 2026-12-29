//! The reads of the screens on a small content.db made from the schema: what the API's routes answer, as JSON
//! (the routes serialize these values; their own tests run on talib-api's router).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use rusqlite::Connection;
use serde::Serialize;
use serde_json::{Value, json};
use talib_core::{
    books, expressions, lists, narrators, nodes, relations, services, takhreej, taqrib, trees,
};

fn db() -> Connection {
    let conn = Connection::open_in_memory().unwrap();
    talib_core::schema::Schema::load().create(&conn).unwrap();
    talib_core::content::register_text_function(&conn).unwrap();
    conn.execute_batch(
        "INSERT INTO author (id, name, short_name, death_year) VALUES (1, 'a', 'a', 100);
         INSERT INTO book (id, title, author_id) VALUES (1, 'كتاب', 1);
         INSERT INTO node (id, book_id, parent_id, sibling_ord, is_leaf, is_paragraph, content, tarf)
           VALUES (10, 1, 0, 1, 1, 1, 'نص', 'ط');",
    )
    .unwrap();
    conn
}

/// A read's answer as JSON.
fn json<T: Serialize>(r: rusqlite::Result<T>) -> Value {
    serde_json::to_value(r.unwrap()).unwrap()
}

#[test]
fn a_book_is_its_record_and_a_missing_one_none() {
    let conn = db();
    assert_eq!(json(books::book(&conn, 1))["title"], "كتاب");
    assert!(books::book(&conn, 99).unwrap().is_none());
}

#[test]
fn a_cycle_in_the_subject_tree_ends_the_walk() {
    let conn = db();
    conn.execute_batch(
        "INSERT INTO subject (id, title, parent_id) VALUES (1, 'أ', 2), (2, 'ب', 1);
         INSERT INTO subject_hit (subject_id, node_id) VALUES (1, 10);",
    )
    .unwrap();
    let v = json(services::subjects_of_node(&conn, 10));
    assert_eq!(v[0]["title"], "ب ‹ أ");
}

#[test]
fn a_card_is_the_book_the_opening_words_the_number_and_the_place() {
    let conn = db();
    // texts left NULL: t() reads only the packed blobs of the real data
    conn.execute_batch(
        "INSERT INTO book (id, title, author_id) VALUES (2, 'آخر', 1);
         INSERT INTO node (id, book_id, parent_id, sibling_ord, is_leaf, is_paragraph)
           VALUES (20, 2, 0, 1, 1, 1), (21, 1, 0, 2, 1, 1);
         UPDATE node SET part_num = 9, page_num = 22 WHERE id = 21;
         INSERT INTO hadith (node_id, numbering_print1) VALUES (21, '7');",
    )
    .unwrap();
    assert_eq!(
        json(nodes::cards_by_ids(&conn, &[20, 99, 21])),
        json!([
            {"id": 21, "book_id": 1, "book_title": "كتاب", "tarf": null, "number": "7", "part": 9, "page": 22},
            {"id": 20, "book_id": 2, "book_title": "آخر", "tarf": null, "number": null, "part": null, "page": null},
        ])
    );
    // a text is the card and the content, in the same order
    assert_eq!(
        json(nodes::texts_by_ids(&conn, &[20, 99, 21])),
        json!([
            {"id": 21, "book_id": 1, "book_title": "كتاب", "tarf": null, "number": "7", "part": 9, "page": 22, "content": null},
            {"id": 20, "book_id": 2, "book_title": "آخر", "tarf": null, "number": null, "part": null, "page": null, "content": null},
        ])
    );
}

#[test]
fn the_narrator_totals_count_every_name_and_the_reporting_ones() {
    let conn = db();
    conn.execute_batch(
        "INSERT INTO narrator (id, name, is_narrator, has_narrations) VALUES
           (1, 'أ', 1, 1), (2, 'ب', 1, 0), (3, 'ج', 0, 1), (4, 'د', NULL, NULL), (5, 'ه', 1, 1);",
    )
    .unwrap();
    assert_eq!(
        json(narrators::totals(&conn)),
        json!({"names": 5, "reporting": 2})
    );
}

#[test]
fn the_verdicts_of_a_list_carry_ibn_hajar_s_own_words() {
    let conn = db();
    conn.execute_batch(
        "INSERT INTO narrator (id, name, rank_ibn_hajar, tabaqa) VALUES
           (1, 'أ', ' صدوق يخطئ ', 'السابعة'), (2, 'ب', '', 'الثالثة'), (3, 'ج', NULL, NULL);",
    )
    .unwrap();
    let found = taqrib::verdicts_of(&conn, &[3, 1, 99, 2]).unwrap();
    let words: Vec<_> = found
        .iter()
        .map(|v| (v.id, v.rank_ibn_hajar.as_deref()))
        .collect();
    // in the order asked, the unknown id left out; the words trimmed, none for empty ones
    assert_eq!(words, [(3, None), (1, Some("صدوق يخطئ")), (2, None)]);
    assert_eq!(found[1].verdict.rank, Some(5));
    assert_eq!(found[0].verdict, taqrib::Verdict::NONE);
    assert_eq!(found[2].verdict, taqrib::Verdict::UNRANKED);
}

// «ثقة» first is Ibn Hajar's own grade, though he names another critic's توثيق after it; words that only report
// another critic's (and a ثقة of his) give no rank
#[test]
fn ibn_hajar_s_own_thiqa_ranks_and_another_critic_s_does_not() {
    let conn = db();
    conn.execute_batch(
        "INSERT INTO narrator (id, name, rank_ibn_hajar) VALUES
           (1, 'أ', 'ثقة، وثقه أحمد'), (2, 'ب', 'وثقه العجلي، وقال أبو زرعة: ثقة');",
    )
    .unwrap();
    let found = taqrib::verdicts_of(&conn, &[1, 2]).unwrap();
    assert_eq!(
        (found[0].verdict.rank, found[0].verdict.grade),
        (Some(3), taqrib::Grade::Thiqa)
    );
    assert_eq!(found[1].verdict, taqrib::Verdict::UNRANKED);
}

// a compiler of one of the books (al-Hakim, …) whom neither the Taqrib nor al-Dhahabi grades has the grade of the
// first of his entries that gives one, Lisan al-Mizan before the Siyar, read without the tags (whose attributes name
// other men); a narrator with the same entries who compiled nothing keeps having none
#[test]
fn a_compiler_without_a_grade_has_the_grade_of_his_first_graded_entry() {
    use talib_core::taqrib::{Critic, Grade, Source, Verdict};
    use talib_core::text::{Dictionary, TextCodec};
    let conn = Connection::open_in_memory().unwrap();
    talib_core::schema::Schema::load().create(&conn).unwrap();
    let raw = "الحاكم الحافظ الثقة صدوق صاحب المستدرك علم ربط "
        .repeat(4)
        .into_bytes();
    let mut codec = TextCodec::new(&Dictionary::from_bytes(raw.clone())).unwrap();
    conn.execute(
        "INSERT INTO _dict (tbl, col, version, sha256, bytes) VALUES ('node', 'content', 1, '', ?1)",
        [&raw],
    )
    .unwrap();
    talib_core::content::register_text_function(&conn).unwrap();
    conn.execute_batch(
        "INSERT INTO author (id, name) VALUES (1, 'a');
         INSERT INTO book (id, title, author_id, compiler_id) VALUES
           (1, 'المستدرك', 1, 7), (2, 'لسان الميزان', 1, NULL), (3, 'سير أعلام النبلاء', 1, NULL),
           (4, 'المعجم', 1, 9), (5, 'السنن', 1, 10);
         INSERT INTO narrator (id, name) VALUES (7, 'الحاكم'), (8, 'غيره'), (9, 'ج'), (10, 'د');
         INSERT INTO narrator_biography_source (narrator_id, service_node_id) VALUES
           (7, 20), (7, 30), (8, 20), (8, 30), (9, 21), (10, 22), (10, 31);",
    )
    .unwrap();
    for (node, book, text) in [
        // 7 and 8: Lisan gives no grade, the Siyar does after a tag
        (20, 2, "الحاكم صاحب المستدرك"),
        (30, 3, r#"<علم ربط="1">الحاكم</علم> الحافظ الثقة"#),
        // 9: a grade in a tag's attribute only
        (21, 2, r#"<علم ربط=" الثقة ">الحاكم</علم> صاحب المستدرك"#),
        // 10: graded in both, Lisan's comes first
        (22, 2, "الحاكم صدوق"),
        (31, 3, "الحاكم الثقة"),
    ] {
        conn.execute(
            "INSERT INTO node (id, book_id, parent_id, sibling_ord, is_leaf, is_paragraph, content)
             VALUES (?1, ?2, 0, 1, 1, 1, ?3)",
            rusqlite::params![node, book, codec.encode(text).unwrap()],
        )
        .unwrap();
    }
    let found = taqrib::verdicts_of(&conn, &[7, 8, 9, 10]).unwrap();
    let of = |i: usize| {
        let v = &found[i].verdict;
        (v.grade, v.by, v.from)
    };
    assert_eq!(
        of(0),
        (Grade::Thiqa, Some(Critic::Dhahabi), Some(Source::Siyar))
    );
    assert_eq!(found[1].verdict, Verdict::NONE);
    assert_eq!(found[2].verdict, Verdict::NONE);
    assert_eq!(
        of(3),
        (Grade::Saduq, Some(Critic::IbnHajar), Some(Source::Lisan))
    );
}

#[test]
fn the_hits_of_a_subject_take_in_the_subjects_under_it_once_each() {
    let conn = db();
    // 1 ← 2 ← 3, and 4 ↔ 5 a cycle; 51 is past the last node of the books
    conn.execute_batch(
        "INSERT INTO node (id) VALUES (50);
         INSERT INTO subject (id, title, parent_id) VALUES (1, 'أ', 0), (2, 'ب', 1), (3, 'ج', 2), (4, 'د', 5), (5, 'ه', 4);
         INSERT INTO subject_hit (subject_id, node_id) VALUES
           (1, 30), (2, 10), (3, 20), (3, 10), (2, 30), (4, 40), (5, 41), (3, 51);",
    )
    .unwrap();
    let hits = |s: i64| trees::subject_hits(&conn, s).unwrap();
    assert_eq!(hits(1), [10, 20, 30]);
    assert_eq!(hits(2), [10, 20, 30]);
    assert_eq!(hits(3), [10, 20]);
    assert_eq!(hits(4), [40, 41]);
    assert_eq!(hits(99), [0_i64; 0]);
    assert_eq!(trees::subject_hit_count(&conn, 1).unwrap(), 3);
    // the subject alone (not those under it): its own links, once each, ascending
    let own = |s: i64| trees::subject_own_hits(&conn, s).unwrap();
    assert_eq!(own(1), [30]);
    assert_eq!(own(2), [10, 30]);
    assert_eq!(own(3), [10, 20]);
    assert_eq!(own(99), [0_i64; 0]);
}

#[test]
fn the_services_of_a_hadith_follow_its_flags() {
    let conn = db();
    conn.execute_batch(
        "INSERT INTO service_kind (bit, code, original_column) VALUES
           (0, 'takhreej', 'Takhreg'), (2, 'narrators', 'Rwah'), (7, 'sharh', 'Sharh');
         UPDATE node SET services_mask = 133 WHERE id = 10;",
    )
    .unwrap();
    // the narrators' flag is set but that service is not offered: its names are in the chain (isnad)
    let v = json(services::hadith_services(&conn, 10));
    assert_eq!(v.as_array().map(Vec::len), Some(2), "{v}");
    assert_eq!(v[0]["name"], "التخريج");
    assert_eq!(v[1]["code"], "sharh");
    assert_eq!(json(services::hadith_services(&conn, 99)), json!([]));
    assert_eq!(json(services::service_texts(&conn, 10, &[6])), json!([]));
}

#[test]
fn a_service_text_is_cited_by_part_and_page_with_its_passage() {
    let conn = db();
    // texts left NULL: t() reads only the packed blobs of the real data
    conn.execute_batch(
        "INSERT INTO node (id, book_id, parent_id, sibling_ord, is_leaf, is_paragraph, part_num, page_num)
           VALUES (30, 1, 0, 2, 1, 1, 3, 41), (31, 1, 0, 3, 1, 1, 1, 7);
         INSERT INTO hadith_service (hadith_id, seq, service_node_id, type_id, reserve)
           VALUES (10, 1, 30, 7, 81002621), (10, 2, 31, 6, NULL), (10, 3, 31, 6, 0), (10, 4, 30, 7, 81002622),
                  (10, 5, 30, 7, 81002621);",
    )
    .unwrap();
    assert_eq!(
        json(services::service_texts(&conn, 10, &[6, 7])),
        json!([
            // each text once, where its first row is, with every passage its rows name, each once
            {"id": 30, "book_id": 1, "book_title": "كتاب", "content": null, "part": 3, "page": 41,
             "links": [81002621, 81002622], "roles": []},
            // a reserve of 0 is none
            {"id": 31, "book_id": 1, "book_title": "كتاب", "content": null, "part": 1, "page": 7, "links": [], "roles": []},
        ])
    );
}

#[test]
fn the_commentaries_are_its_own_then_those_of_its_takhreej_by_book() {
    let conn = db();
    // hadith 10 (groups 5 and 6) with its own text in book 3; 11 in both its groups, 12 in one, 13 in another
    conn.execute_batch(
        "INSERT INTO book (id, title, author_id) VALUES (2, 'فتح', 1), (3, 'منهاج', 1);
         INSERT INTO node (id, book_id, parent_id, sibling_ord, is_leaf, is_paragraph) VALUES (11, 1, 0, 2, 1, 1),
           (12, 1, 0, 3, 1, 1), (13, 1, 0, 4, 1, 1), (20, 2, 0, 1, 1, 1), (21, 2, 0, 2, 1, 1), (22, 2, 0, 3, 1, 1),
           (30, 3, 0, 1, 1, 1), (31, 3, 0, 2, 1, 1);
         INSERT INTO takhreej (hadith_id, seq, group_id) VALUES (10, 1, 5), (10, 2, 6), (11, 1, 5), (11, 2, 6), (12, 1, 6),
           (13, 1, 7);
         INSERT INTO hadith_service (hadith_id, seq, service_node_id, type_id) VALUES (10, 1, 31, 6), (10, 2, 22, 8),
           (11, 1, 21, 6), (11, 2, 31, 6), (12, 1, 20, 6), (12, 2, 30, 6), (12, 3, 21, 6), (13, 1, 22, 6);",
    )
    .unwrap();
    // its own first, and its book's others with it; a text of two hadiths once; not the other service (22), nor what
    // explains a hadith of another group
    assert_eq!(services::commentaries(&conn, 10).unwrap(), [31, 30, 20, 21]);
    assert_eq!(services::commentaries(&conn, 13).unwrap(), [22]);
    assert!(services::commentaries(&conn, 99).unwrap().is_empty());
}

#[test]
fn the_takhreej_books_come_by_their_authors_death_each_node_once() {
    let conn = db();
    // the hadith 10 has no takhreej flag: the takhreej books' passages offer «التخريج» all the same
    conn.execute_batch(
        "INSERT INTO service_kind (bit, code, original_column) VALUES (0, 'takhreej', 'Takhreg'), (7, 'sharh', 'Sharh');
         UPDATE node SET services_mask = 128 WHERE id = 10;
         INSERT INTO book (id, title, author_id, takhreej_author_death_year) VALUES
           (90, 'إتحاف المهرة', 1, 852), (75, 'العلل الواردة', 1, 385), (64, 'التلخيص الحبير', 1, 852);
         INSERT INTO node (id, book_id, parent_id, sibling_ord, is_leaf, is_paragraph, part_num, page_num) VALUES
           (900, 90, 0, 1, 1, 1, 12, 338), (750, 75, 0, 1, 1, 1, 2, 191), (640, 64, 0, 1, 1, 1, 4, 242),
           (751, 75, 0, 2, 1, 1, 2, 195);
         INSERT INTO hadith_service (hadith_id, seq, service_node_id, type_id, reserve) VALUES
           (10, 1, 900, 8, 0), (10, 2, 751, 8, 7512), (10, 3, 750, 8, 7502), (10, 4, 640, 8, NULL),
           (10, 5, 751, 8, 7511), (10, 6, 751, 8, 7512), (10, 7, 30, 6, NULL);",
    )
    .unwrap();
    let refs = |h| json(talib_core::takhreej::takhreej_books(&conn, h));
    let r = |node, book, title, part, page, links: &[i64]| {
        json!({"node_id": node, "book_id": book, "book_title": title, "part": part, "page": page,
               "hadith_number": null, "link_ids": links})
    };
    assert_eq!(
        refs(10),
        json!([
            r(750, 75, "العلل الواردة", 2, 191, &[7502]),
            // one node once, with every passage its rows name
            r(751, 75, "العلل الواردة", 2, 195, &[7512, 7511]),
            // the same death year: by node
            r(640, 64, "التلخيص الحبير", 4, 242, &[]),
            r(900, 90, "إتحاف المهرة", 12, 338, &[]),
        ])
    );
    assert_eq!(refs(99), json!([]));
    let v = json(services::hadith_services(&conn, 10));
    assert_eq!(v[0]["code"], "takhreej", "{v}");
    assert_eq!(v[1]["code"], "sharh", "{v}");
}

#[test]
fn the_takhreej_of_a_hadith_is_by_the_books_order_each_narration_once() {
    let conn = db();
    // two books, the second first in the app's lists; 10 and 21 share two groups, 20 one; 22 is in none, 23 no hadith
    conn.execute_batch(
        "INSERT INTO book (id, title, author_id, sort_order, takhreej_book, takhreej_author, takhreej_author_death_year)
           VALUES (2, 'صحيح البخاري', 1, 1, 'صحيحه', 'البخاري', 256);
         UPDATE book SET sort_order = 2 WHERE id = 1;
         UPDATE node SET content = NULL WHERE id = 10;
         INSERT INTO node (id, book_id, parent_id, sibling_ord, is_leaf, is_paragraph, part_num, page_num) VALUES
           (20, 2, 0, 1, 1, 1, 1, 20), (21, 2, 0, 2, 1, 1, 1, 6), (22, 2, 0, 3, 1, 1, 8, 140), (23, 2, 0, 4, 1, 1, 9, 1);
         INSERT INTO hadith (node_id, numbering_original, numbering_print1) VALUES
           (10, '3', ' '), (20, '1', '54 '), (21, '2', '1'), (22, '4', '6689');
         INSERT INTO takhreej (hadith_id, seq, group_id) VALUES (10, 1, 7), (10, 2, 8), (10, 3, 7), (20, 1, 7), (21, 1, 8),
           (21, 2, 7);",
    )
    .unwrap();
    let takhreej = |h| json(talib_core::takhreej::narrations(&conn, h));
    let bukhari = |id, number, page, groups: &[i64]| {
        json!({"id": id, "book_id": 2, "title": "صحيح البخاري", "author": "البخاري", "author_death_year": 256,
               "cited_as": "صحيحه", "number": number, "part": 1, "page": page, "groups": groups, "same_words": null})
    };
    let own = json!({"id": 10, "book_id": 1, "title": "كتاب", "author": null, "author_death_year": null,
                     "cited_as": null, "number": null, "part": null, "page": null, "groups": [7, 8], "same_words": null});
    assert_eq!(
        takhreej(10),
        json!([
            bukhari(20, "54", 20, &[7]),
            bukhari(21, "1", 6, &[7, 8]),
            own
        ])
    );
    // in no group: alone; a text that is no hadith, and an unknown one: none
    assert_eq!(takhreej(22)[0]["number"], "6689");
    assert_eq!(takhreej(22)[0]["groups"], json!([]));
    assert_eq!(takhreej(22).as_array().map(Vec::len), Some(1));
    assert_eq!(takhreej(23), json!([]));
    assert_eq!(takhreej(99), json!([]));

    // texts as they are, not packed
    conn.create_scalar_function(
        "t",
        1,
        rusqlite::functions::FunctionFlags::SQLITE_DETERMINISTIC,
        |ctx| ctx.get::<Option<String>>(0),
    )
    .unwrap();
    // which of them have its words: 20 all of them in a longer text, 21 other words on the same matter
    let words = |id, matn: &str| {
        let content = format!("<حديث>حدثنا فلان {matn}</حديث>");
        conn.execute(
            "UPDATE node SET content = ?2 WHERE id = ?1",
            rusqlite::params![id, content],
        )
        .unwrap();
    };
    words(
        10,
        "<متن نوع=\"مرفوع\">خيركم من تعلم القرآن وعلمه الناس</متن>",
    );
    words(
        20,
        "<متن نوع=\"مرفوع\">أيها الناس خيركم من تعلم القرآن وعلمه الناس ، ثم نزل عن المنبر</متن>",
    );
    words(
        21,
        "<متن نوع=\"مرفوع\">الماهر بالقرآن مع السفرة الكرام البررة</متن>",
    );
    let same = |h| -> Vec<Value> {
        takhreej(h)
            .as_array()
            .unwrap()
            .iter()
            .map(|n| n["same_words"].clone())
            .collect()
    };
    assert_eq!(same(10), [json!(true), json!(false), json!(true)]);
    // a text whose matn is not tagged does not have them, and from it nothing is compared
    words(21, "بمثله");
    assert_eq!(same(10), [json!(true), json!(false), json!(true)]);
    assert_eq!(same(21), [json!(null), json!(null), json!(null)]);
}

#[test]
fn the_narrators_of_a_relation_type_are_counted() {
    let conn = db();
    conn.execute_batch(
        "INSERT INTO narrator_relation (first_id, second_id, say_id, type_id, is_teacher) VALUES
           (5, 0, 1, 5, 0), (5, 0, 2, 5, 0), (7, 0, 3, 5, 0), (9, 0, 4, 3, 0);",
    )
    .unwrap();
    assert_eq!(
        relations::narrators_of_type(&conn, 5).unwrap(),
        [(5, 2), (7, 1)]
    );
}

#[test]
fn the_scholars_of_the_topics_are_counted() {
    let conn = db();
    conn.execute_batch(
        "INSERT INTO expression_saying (topic_node_id, scholar_id, service_node_id, link_id) VALUES
           (5, 7, 10, 1), (6, 7, 10, 1), (5, 9, 10, 1);",
    )
    .unwrap();
    assert_eq!(
        expressions::scholars_of_topics(&conn).unwrap(),
        [(7, 2), (9, 1)]
    );
}

#[test]
fn a_topic_has_the_texts_listed_for_it_and_those_that_define_it_once_each() {
    let conn = db();
    conn.execute_batch(
        "INSERT INTO expression_hit (topic_node_id, hit_id) VALUES (5, 20), (5, 10), (5, 10), (6, 40);",
    )
    .unwrap();
    // alone, and in a list of terms (`ربط=" 5 "`)
    for (tag, in_list, nodes) in [
        ("شرح_مصطلح", false, vec![15]),
        ("شرح_مصطلح", true, vec![20, 30]),
        ("مصطلح", true, vec![50]),
    ] {
        conn.execute(
            "INSERT INTO markup_link (tag, in_list, link, nodes) VALUES (?1, ?2, 5, ?3)",
            rusqlite::params![tag, in_list, talib_core::packed::pack_ids(&nodes).unwrap()],
        )
        .unwrap();
    }
    assert_eq!(expressions::hits(&conn, 5).unwrap(), [10, 15, 20, 30]);
    assert_eq!(expressions::hits(&conn, 6).unwrap(), [40]);
}

#[test]
fn the_hadith_with_a_compound_matn_are_listed_once() {
    let conn = db();
    conn.execute_batch(
        "INSERT INTO compound_matn (id, hadith_id) VALUES (1, 10), (2, 10), (3, 11);",
    )
    .unwrap();
    assert_eq!(lists::compound_hadith(&conn).unwrap(), [10, 11]);
}

#[test]
fn the_witnesses_are_under_the_first_man_of_their_chains_in_the_order_met() {
    let conn = db();
    // hadith 10 and its witnesses in one matn group: 40 (book 1), 20 and 21 (book 2, before it by id), 22 with no
    // chain; 23 is a parallel of the hadith (the same takhreej group), no witness
    conn.execute_batch(
        "INSERT INTO book (id, title, author_id) VALUES (2, 'آخر', 1);
         INSERT INTO node (id, book_id, parent_id, sibling_ord, is_leaf, is_paragraph) VALUES (20, 2, 0, 1, 1, 1),
           (21, 2, 0, 2, 1, 1), (22, 2, 0, 3, 1, 1), (23, 2, 0, 4, 1, 1), (40, 1, 0, 2, 1, 1);
         INSERT INTO matn_group_member (hadith_id, seq, group_id) VALUES (10, 1, 1), (20, 1, 1), (21, 1, 1), (22, 1, 1),
           (23, 1, 1), (40, 1, 1);
         INSERT INTO takhreej (hadith_id, seq, group_id) VALUES (10, 1, 5), (23, 1, 5);
         INSERT INTO isnad_narrator (isnad_id, pos, narrator_id) VALUES (1, 1, 70), (1, 2, 99), (2, 1, 80), (2, 2, 99),
           (3, 1, 70), (3, 2, 98), (4, 1, 90);
         INSERT INTO hadith_isnad (hadith_id, isnad_id, isnad_kind, tahdith_chain_id) VALUES (40, 2, 1, 0),
           (20, 1, 1, 0), (20, 2, 1, 0), (20, 3, 1, 0), (21, 1, 1, 0), (23, 4, 1, 0);",
    )
    .unwrap();
    assert_eq!(
        json(takhreej::witnesses(&conn, 10)),
        json!([
            {"narrator_id": 80, "hadith_ids": [40, 20]},
            {"narrator_id": 70, "hadith_ids": [20, 21]},
        ])
    );
    assert_eq!(json(takhreej::witnesses(&conn, 99)), json!([]));
}
