//! The markup index built from a real `content.db` (TALIB_CONTENT_DB; node texts are the same in schema 2 and later).
//! Ignored by default (about a minute): `cargo test -p talib-core --release --test markup_index_real -- --ignored --nocapture`.

#[path = "support/attr_query.rs"]
mod attr_query;

use rusqlite::{Connection, OpenFlags};
use talib_core::{content::register_text_function, markup_index, packed};

fn ids<K>(rows: &[(K, Vec<u8>)]) -> usize {
    rows.iter()
        .map(|(_, b)| packed::unpack_ids(b).unwrap().len())
        .sum()
}

fn bytes<K>(rows: &[(K, Vec<u8>)]) -> usize {
    rows.iter().map(|(_, b)| b.len()).sum()
}

#[test]
#[ignore = "needs a content.db"]
fn the_index_of_the_real_corpus_has_the_measured_size() {
    let path = std::env::var("TALIB_CONTENT_DB").expect("TALIB_CONTENT_DB");
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    register_text_function(&conn).unwrap();
    let t = std::time::Instant::now();
    let index = markup_index::build_from_db(&conn)
        .expect("every cell parses and every ربط has a known form");
    println!(
        "{:.0?}: markup_link {} rows, {} ids, {} bytes; hadith_number {} rows, {} ids, {} bytes",
        t.elapsed(),
        index.links.len(),
        ids(&index.links),
        bytes(&index.links),
        index.numbers.len(),
        ids(&index.numbers),
        bytes(&index.numbers)
    );
    assert_eq!(index.links.len(), 195_340);
    assert_eq!(ids(&index.links), 4_847_391);
    assert_eq!(index.numbers.len(), 117_114);
    assert_eq!(ids(&index.numbers), 592_994);
}

/// An in-memory connection that sees the tables of the real file through temporary views and holds the two index
/// tables itself (the file may be an older schema version without them).
fn with_index(path: &str) -> Connection {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute(
        "ATTACH DATABASE ?1 AS src",
        [format!("file:{path}?mode=ro")],
    )
    .or_else(|_| conn.execute("ATTACH DATABASE ?1 AS src", [path]))
    .unwrap();
    for t in ["node", "hadith", "book", "_dict"] {
        conn.execute_batch(&format!("CREATE TEMP VIEW {t} AS SELECT * FROM src.{t}"))
            .unwrap();
    }
    register_text_function(&conn).unwrap();
    conn.execute_batch(
        "CREATE TEMP TABLE markup_link (tag TEXT, in_list INTEGER, link INTEGER, nodes BLOB, PRIMARY KEY (tag, in_list, link)) WITHOUT ROWID;
         CREATE TEMP TABLE hadith_number (kind INTEGER, token TEXT, nodes BLOB, PRIMARY KEY (kind, token)) WITHOUT ROWID;",
    )
    .unwrap();
    let index = markup_index::build_from_db(&conn).unwrap();
    for ((tag, in_list, link), nodes) in &index.links {
        conn.execute(
            "INSERT INTO markup_link (tag, in_list, link, nodes) VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![tag, in_list, link, nodes],
        )
        .unwrap();
    }
    for ((kind, token), nodes) in &index.numbers {
        conn.execute(
            "INSERT INTO hadith_number (kind, token, nodes) VALUES (?1, ?2, ?3)",
            rusqlite::params![kind, token, nodes],
        )
        .unwrap();
    }
    conn
}

#[test]
#[ignore = "needs a content.db"]
fn the_books_of_a_narrator_are_the_expected_ones() {
    let conn = with_index(&std::env::var("TALIB_CONTENT_DB").expect("TALIB_CONTENT_DB"));
    let t = std::time::Instant::now();
    let books = markup_index::narrator_books(&conn, 4424).unwrap();
    println!(
        "RawiBooks(4424): {} books in {:?}",
        books.len(),
        t.elapsed()
    );
    // 23 rows, the first ones (1, صحيح البخاري, 1), (2, صحيح مسلم, 7), (27, المنتقى, 12)
    assert_eq!(books.len(), 23);
    assert_eq!(books[0], (1, Some("صحيح البخاري".to_owned()), 1));
    assert_eq!(books[1], (2, Some("صحيح مسلم".to_owned()), 7));
    assert!(books.contains(&(27, Some("المنتقى".to_owned()), 12)));
    assert!(markup_index::check(&conn).unwrap().is_empty());
}

#[test]
#[ignore = "needs a content.db"]
fn the_index_and_the_bounded_parse_agree_on_the_real_corpus() {
    use attr_query::AttrQuery;
    let conn = with_index(&std::env::var("TALIB_CONTENT_DB").expect("TALIB_CONTENT_DB"));
    let cases = [
        (r#"Attributes(راوي,ربط="4424")"#, "راوي", false, 4424),
        (
            r#"Attributes(شرح_مصطلح,ربط="* 26 *")"#,
            "شرح_مصطلح",
            true,
            26,
        ),
        (
            r#"Attributes(علم_مكان,ربط="80004911")"#,
            "علم_مكان",
            false,
            80_004_911,
        ),
    ];
    let queries: Vec<AttrQuery> = cases
        .iter()
        .map(|c| AttrQuery::parse(c.0).unwrap())
        .collect();
    let mut scanned: Vec<Vec<i64>> = vec![Vec::new(); cases.len()];
    let mut stmt = conn
        .prepare("SELECT id, t(content) FROM node WHERE content IS NOT NULL ORDER BY id")
        .unwrap();
    let mut rows = stmt.query([]).unwrap();
    while let Some(r) = rows.next().unwrap() {
        let (id, text): (i64, Option<String>) = (r.get(0).unwrap(), r.get(1).unwrap());
        let Some(text) = text else { continue };
        for (i, q) in queries.iter().enumerate() {
            if q.matches_cell(&text).unwrap() {
                scanned[i].push(id);
            }
        }
    }
    for (i, (_, tag, in_list, link)) in cases.iter().enumerate() {
        let indexed = markup_index::nodes(&conn, tag, *in_list, *link).unwrap();
        println!("{tag} {link}: {} nodes", indexed.len());
        assert!(!indexed.is_empty());
        assert_eq!(indexed, scanned[i], "{tag} {link}");
    }
}

#[test]
#[ignore = "needs a content.db"]
fn the_speed_targets_of_d9_hold_on_the_real_corpus() {
    // RawiBooks of the narrator with the longest list, and a find-by-number, each within 50 ms (on the laptop)
    let db = talib_core::content::ContentDb::open(std::path::Path::new(
        &std::env::var("TALIB_CONTENT_DB").expect("TALIB_CONTENT_DB"),
    ))
    .unwrap();
    let conn = db.into_connection();
    let (narrator, len): (i64, i64) = conn
        .query_row(
            "SELECT link, length(nodes) FROM markup_link WHERE tag = 'راوي' AND in_list = 0 ORDER BY length(nodes) DESC LIMIT 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    // the best of five runs after a first one: the target is for a running program, and one cold measure flakes
    let best = |f: &dyn Fn() -> usize| {
        f();
        (0..5)
            .map(|_| {
                let t = std::time::Instant::now();
                let n = f();
                (t.elapsed(), n)
            })
            .min()
            .unwrap()
    };
    let (rawi, books) = best(&|| markup_index::narrator_books(&conn, narrator).unwrap().len());
    println!(
        "RawiBooks({narrator}), list of {len} bytes: {} books in {rawi:?}",
        books
    );
    // the lookup reads every hadith numbered 1 (printed) before keeping those of the book
    let (number, hits) = best(&|| {
        markup_index::hadith_numbered_in_book(&conn, 2, "1", 1)
            .unwrap()
            .len()
    });
    println!("find by number 1 (printed) in book 1: {hits} hadiths in {number:?}");
    let factor: f64 = std::env::var("TALIB_PERF_FACTOR")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1.0);
    let limit = std::time::Duration::from_secs_f64(0.050 * factor);
    assert!(rawi <= limit, "RawiBooks took {rawi:?}");
    assert!(number <= limit, "find by number took {number:?}");
}

#[test]
#[ignore = "needs a content.db"]
fn the_hadiths_of_the_longest_list_in_each_book_are_its_counts_and_fast() {
    // the narrator with the longest list (أبو هريرة): in each of his books, the hadiths listed are as many as counted,
    // and the slowest book's list is read within 5 ms (the best of five runs, on the laptop)
    let db = talib_core::content::ContentDb::open(std::path::Path::new(
        &std::env::var("TALIB_CONTENT_DB").expect("TALIB_CONTENT_DB"),
    ))
    .unwrap();
    let conn = db.into_connection();
    let narrator: i64 = conn
        .query_row(
            "SELECT link FROM markup_link WHERE tag = 'راوي' AND in_list = 0 ORDER BY length(nodes) DESC LIMIT 1",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let books = markup_index::narrator_books(&conn, narrator).unwrap();
    let mut slowest = std::time::Duration::ZERO;
    for (book, _, count) in &books {
        let hadiths = markup_index::narrator_hadiths_in_book(&conn, narrator, *book).unwrap();
        assert_eq!(i64::try_from(hadiths.len()).unwrap(), *count, "book {book}");
        let t = (0..5)
            .map(|_| {
                let t = std::time::Instant::now();
                markup_index::narrator_hadiths_in_book(&conn, narrator, *book).unwrap();
                t.elapsed()
            })
            .min()
            .unwrap();
        slowest = slowest.max(t);
    }
    println!(
        "narrator {narrator}: {} books, the slowest book's hadiths in {slowest:?}",
        books.len()
    );
    let factor: f64 = std::env::var("TALIB_PERF_FACTOR")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1.0);
    assert!(slowest <= std::time::Duration::from_secs_f64(0.005 * factor));
}

#[test]
#[ignore = "needs a content.db"]
fn the_facts_narrator_books_relies_on_hold_in_the_data() {
    // narrator_books bisects each book's run of a narrator's list and asks only the first node of a run whether it is
    // a hadith node: right only while (1) a book's node ids are contiguous and (2) the nodes of one book that name a
    // narrator are all hadith nodes or none. A data release that breaks either would miscount without a word.
    let db = talib_core::content::ContentDb::open(std::path::Path::new(
        &std::env::var("TALIB_CONTENT_DB").expect("TALIB_CONTENT_DB"),
    ))
    .unwrap();
    let conn = db.into_connection();
    let gaps: i64 = conn
        .query_row(
            "SELECT count(*) FROM (SELECT book_id FROM node GROUP BY book_id HAVING max(id) - min(id) + 1 != count(*))",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(gaps, 0, "books whose node ids are not contiguous");
    let mut book_of = conn
        .prepare("SELECT n.book_id, h.node_id IS NOT NULL FROM node n LEFT JOIN hadith h ON h.node_id = n.id WHERE n.id = ?1")
        .unwrap();
    let mut lists = conn
        .prepare("SELECT link, nodes FROM markup_link WHERE tag = 'راوي' AND in_list = 0")
        .unwrap();
    let mut rows = lists.query([]).unwrap();
    let mut mixed = Vec::new();
    while let Some(r) = rows.next().unwrap() {
        let (narrator, blob): (i64, Vec<u8>) = (r.get(0).unwrap(), r.get(1).unwrap());
        let mut kinds: std::collections::HashMap<i64, bool> = std::collections::HashMap::new();
        for node in talib_core::packed::unpack_ids(&blob).unwrap() {
            let (book, hadith): (i64, bool) = book_of
                .query_row([node], |r| Ok((r.get(0)?, r.get(1)?)))
                .unwrap();
            if *kinds.entry(book).or_insert(hadith) != hadith {
                mixed.push((narrator, book));
            }
        }
    }
    mixed.dedup();
    assert!(
        mixed.is_empty(),
        "(narrator, book) with hadith and other nodes: {:?}",
        &mixed[..mixed.len().min(10)]
    );
}

#[test]
#[ignore = "needs a content.db"]
fn the_places_of_a_name_or_a_poem_of_the_indexes_come_from_the_index_as_the_scan_finds_them() {
    // a click on a name in a text asks for its places (attribute-nodes); the tags of the indexes of names and poetry
    // were read by a scan of every text (about 21 s) until they were indexed
    use talib_core::catalog::{Source, attribute_nodes, attribute_nodes_scan};
    let db = talib_core::content::ContentDb::open(std::path::Path::new(
        &std::env::var("TALIB_CONTENT_DB").expect("TALIB_CONTENT_DB"),
    ))
    .unwrap();
    let conn = db.into_connection();
    let tags: Vec<String> = conn
        .prepare("SELECT DISTINCT tag FROM index_kind WHERE tag <> '' ORDER BY tag")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(tags.len(), 7, "{tags:?}");
    for tag in &tags {
        assert!(
            markup_index::INDEXED_TAGS.contains(&tag.as_str()),
            "{tag} is not indexed"
        );
    }
    let mut slowest = std::time::Duration::ZERO;
    let mut checked = 0;
    for source in [Source::Hadith, Source::Services] {
        let scanned = attribute_nodes_scan(&conn, source).unwrap();
        for ((tag, value), nodes) in &scanned {
            if !tags.contains(tag) {
                continue;
            }
            let t = std::time::Instant::now();
            let found = attribute_nodes(&conn, source, tag, value).unwrap();
            slowest = slowest.max(t.elapsed());
            assert_eq!(&found, nodes, "{tag} {value:?}");
            checked += 1;
        }
    }
    println!("{checked} names and poems of the indexes, the slowest lookup {slowest:?}");
    assert!(checked > 20_000);
    let factor: f64 = std::env::var("TALIB_PERF_FACTOR")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1.0);
    assert!(
        slowest <= std::time::Duration::from_secs_f64(0.050 * factor),
        "{slowest:?}"
    );
}

#[test]
#[ignore = "needs a content.db"]
fn the_hadiths_of_a_form_of_a_narrators_name_come_from_the_index_as_the_scan_finds_them() {
    // «صور الورود»: a form's count opens the hadiths where his name has the form; the form is the اسم of
    // <راوي ربط="N" اسم="…">, which only a scan of every text naming him could read until it was indexed
    use std::collections::{BTreeMap, BTreeSet};
    let db = talib_core::content::ContentDb::open(std::path::Path::new(
        &std::env::var("TALIB_CONTENT_DB").expect("TALIB_CONTENT_DB"),
    ))
    .unwrap();
    let conn = db.into_connection();
    // the scan: (narrator, the written shape) -> (elements, hadith nodes)
    let mut scanned: BTreeMap<(i64, String), (i64, BTreeSet<i64>)> = BTreeMap::new();
    {
        let mut stmt = conn
            .prepare("SELECT h.node_id, t(n.content) FROM hadith h JOIN node n ON n.id = h.node_id WHERE n.content IS NOT NULL")
            .unwrap();
        let mut rows = stmt.query([]).unwrap();
        while let Some(r) = rows.next().unwrap() {
            let (node, content): (i64, String) = (r.get(0).unwrap(), r.get(1).unwrap());
            let content = talib_core::not_names::clear(node, content);
            for e in talib_core::markup::parse(&content).unwrap() {
                if e.tag != "راوي" {
                    continue;
                }
                let (Some(link), Some(shape)) = (e.attrs.get("ربط"), e.attrs.get("اسم"))
                else {
                    continue;
                };
                let link: i64 = link
                    .parse()
                    .expect("a bare ربط on every راوي that has an اسم");
                let entry = scanned.entry((link, shape.clone())).or_default();
                entry.0 += 1;
                entry.1.insert(node);
            }
        }
    }
    // the forms: (narrator, form) -> (frequency summed, shapes)
    let mut forms: BTreeMap<(i64, i64), (i64, Vec<String>)> = BTreeMap::new();
    {
        let mut stmt = conn
            .prepare("SELECT narrator_id, form_text_id, COALESCE(frequency, 0), text_shape FROM narrator_name_form")
            .unwrap();
        let mut rows = stmt.query([]).unwrap();
        while let Some(r) = rows.next().unwrap() {
            let f = forms
                .entry((r.get(0).unwrap(), r.get(1).unwrap()))
                .or_default();
            f.0 += r.get::<_, i64>(2).unwrap();
            if let Some(shape) = r.get::<_, Option<String>>(3).unwrap() {
                f.1.push(shape);
            }
        }
    }
    let mut slowest = (std::time::Duration::ZERO, (0, 0));
    let (mut equal, mut fewer, mut more, mut none, mut repeated) = (0, 0, 0, 0, 0);
    let mut shapes_in_no_text = 0;
    for (&(narrator, form), (frequency, shapes)) in &forms {
        let mut want = BTreeSet::new();
        let mut elements = 0;
        for shape in shapes {
            match scanned.get(&(narrator, shape.clone())) {
                Some((n, nodes)) => {
                    elements += n;
                    want.extend(nodes.iter().copied());
                }
                None => shapes_in_no_text += 1,
            }
        }
        let t = std::time::Instant::now();
        let found = talib_core::narrators::form_hadiths(&conn, narrator, form).unwrap();
        let took = t.elapsed();
        if took > slowest.0 {
            slowest = (took, (narrator, form));
        }
        assert_eq!(
            found,
            want.into_iter().collect::<Vec<_>>(),
            "{narrator} {form}"
        );
        let hadiths = i64::try_from(found.len()).unwrap();
        if found.is_empty() {
            none += 1;
        }
        // a hadith naming him twice in the form is one hadith
        if hadiths < elements {
            repeated += 1;
        }
        match hadiths.cmp(frequency) {
            std::cmp::Ordering::Equal => equal += 1,
            std::cmp::Ordering::Less => fewer += 1,
            std::cmp::Ordering::Greater => {
                more += 1;
                println!(
                    "more hadiths than the count: {narrator} {form} {shapes:?}: {hadiths} > {frequency}, {elements} elements"
                );
            }
        }
        if found.is_empty() {
            println!("in no text: {narrator} {form} {shapes:?}");
        }
    }
    println!(
        "{} forms: hadiths equal to the count {equal}, fewer {fewer}, more {more}, none {none}; \
         a hadith naming him twice in the form in {repeated}; {shapes_in_no_text} shapes of the data in no text; \
         the slowest lookup {:?} ({:?})",
        forms.len(),
        slowest.0,
        slowest.1
    );
    // the count is of occurrences and the list of hadiths, each once; the data's count and the texts' elements
    // differ for a few forms (see data/SOURCE.md)
    assert_eq!(forms.len(), 74_633);
    assert_eq!((equal, fewer, more, none), (72_629, 2_003, 1, 5));
    assert_eq!(repeated, 3_493);
    assert_eq!(shapes_in_no_text, 7);
    // al-A'mash's «الأعمش» (form 14251): counted 10,718 times (10,537 + 173 + 7 + 1) in 10,446 hadiths
    let a = talib_core::narrators::form_hadiths(&conn, 2638, 14_251).unwrap();
    assert_eq!(forms[&(2638, 14_251)].0, 10_718);
    assert_eq!(a.len(), 10_446);
    assert!(a.windows(2).all(|w| w[0] < w[1]));
    // timed again, the best of 3, as the routes' budgets are
    let best = (0..3)
        .map(|_| {
            let t = std::time::Instant::now();
            talib_core::narrators::form_hadiths(&conn, slowest.1.0, slowest.1.1).unwrap();
            t.elapsed()
        })
        .min()
        .unwrap();
    let factor: f64 = std::env::var("TALIB_PERF_FACTOR")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1.0);
    println!("the slowest form again, the best of 3: {best:?}");
    assert!(
        best <= std::time::Duration::from_secs_f64(0.050 * factor),
        "{best:?}"
    );
}
