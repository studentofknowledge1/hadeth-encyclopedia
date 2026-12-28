//! Task 4.4 (search): the service maps index rows to nodes, filters by book and leaf, and reads the result fields.

use std::collections::BTreeSet;

use rusqlite::{Connection, params};
use talib_core::content::ContentDb;
use talib_core::morph::Model;
use talib_core::schema::Schema;
use talib_core::search::index::{Analysis, MemIndex, RowTokens};
use talib_core::search::tantivy_index::build;
use talib_core::search::testdata::toy;
use talib_core::search::{Combine, Mode, SearchRequest, SearchService, SearchServiceError, hits};

/// Five hadith paragraphs, ids 10..14 (the toy index has rows 0..4): books 1 (rows 0-2) and 2 (rows 3-4); row 4 is
/// not a leaf.
fn setup(rows_in_db: usize) -> (tempfile::TempDir, std::path::PathBuf, std::path::PathBuf) {
    setup_with(&toy(), rows_in_db)
}

fn setup_with(
    index: &MemIndex,
    rows_in_db: usize,
) -> (tempfile::TempDir, std::path::PathBuf, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let index_dir = dir.path().join("index");
    build(&index_dir, index, 5).unwrap();
    let db_path = dir.path().join("content.db");
    let conn = Connection::open(&db_path).unwrap();
    conn.execute_batch("PRAGMA foreign_keys = OFF").unwrap();
    Schema::load().create(&conn).unwrap();
    conn.execute(
        "INSERT INTO book (id, title) VALUES (1, 'الأول'), (2, 'الثاني')",
        [],
    )
    .unwrap();
    for i in 0..rows_in_db {
        let book = if i < 3 { 1 } else { 2 };
        let leaf = i32::from(i != 4);
        conn.execute(
            "INSERT INTO node (id, book_id, parent_id, sibling_ord, is_leaf, is_paragraph, tarf, part_num, page_num)
             VALUES (?1, ?2, 0, ?3, ?4, 1, ?5, 1, ?6)",
            params![10 + i as i64, book, i as i64, leaf, Vec::<u8>::new(), 100 + i as i64],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO hadith (node_id, numbering_print1) VALUES (?1, ?2)",
            params![10 + i as i64, format!("{i}")],
        )
        .unwrap();
    }
    drop(conn);
    (dir, db_path, index_dir)
}

fn request(text: &str, mode: Mode) -> SearchRequest {
    SearchRequest {
        mode,
        combine: Combine::Any,
        misspell: false,
        text: text.into(),
        book_ids: None,
    }
}

#[test]
fn rows_become_node_ids_and_non_leaves_are_dropped() {
    let (_d, db, ix) = setup(5);
    let svc = SearchService::open(ContentDb::open(&db).unwrap().connection(), &ix).unwrap();
    // root كتب: all five rows of the toy index, row 4 is not a leaf
    let found = svc.find(&request("كتب", Mode::Root)).unwrap();
    assert_eq!(found.ids, vec![10, 11, 12, 13]);
}

// a topic's texts or a narrator's hadiths, filtered as the search's own: leaf hadith paragraphs of the books asked
#[test]
fn a_list_of_nodes_keeps_what_the_search_could_find() {
    let (_d, db, ix) = setup(5);
    let svc = SearchService::open(ContentDb::open(&db).unwrap().connection(), &ix).unwrap();
    // 9 and 99 are not hadith paragraphs, 14 is not a leaf
    let list = [9, 10, 12, 13, 14, 99];
    assert_eq!(svc.searchable(&list, None), [10, 12, 13]);
    assert_eq!(svc.searchable(&list, Some(&[2])), [13]);
    assert_eq!(svc.searchable(&list, Some(&[])), [0_i64; 0]);
    assert_eq!(svc.searchable(&[], None), [0_i64; 0]);
}

#[test]
fn the_book_filter_keeps_only_those_books() {
    let (_d, db, ix) = setup(5);
    let svc = SearchService::open(ContentDb::open(&db).unwrap().connection(), &ix).unwrap();
    let mut req = request("كتب", Mode::Root);
    req.book_ids = Some(vec![2]);
    assert_eq!(svc.find(&req).unwrap().ids, vec![13]);
}

#[test]
fn hits_carry_the_result_list_fields_in_the_order_asked() {
    let (_d, db, _ix) = setup(5);
    let db = ContentDb::open(&db).unwrap();
    let hits = hits(db.connection(), &[13, 10]).unwrap();
    assert_eq!(hits.len(), 2);
    assert_eq!(
        (
            hits[0].node_id,
            hits[0].book_title.as_str(),
            hits[0].numbering_print1.as_deref()
        ),
        (13, "الثاني", Some("3"))
    );
    assert_eq!((hits[1].node_id, hits[1].page_num), (10, Some(100)));
    assert!(
        talib_core::search::hits(db.connection(), &[])
            .unwrap()
            .is_empty()
    );
    // more ids than one statement takes (and than SQLite's bound variables), unknown ones skipped
    let many: Vec<i64> = (0..40_000).map(|i| 14 - i).collect();
    let all = talib_core::search::hits(db.connection(), &many).unwrap();
    assert_eq!(
        all.iter().map(|h| h.node_id).collect::<Vec<_>>(),
        [14, 13, 12, 11, 10]
    );
}

#[test]
fn an_index_that_does_not_match_the_database_is_refused() {
    let (_d, db, ix) = setup(4);
    let err = SearchService::open(ContentDb::open(&db).unwrap().connection(), &ix).unwrap_err();
    assert!(
        matches!(err, SearchServiceError::Mismatch { index: 5, db: 4 }),
        "{err}"
    );
}

#[test]
fn a_query_without_words_is_an_error() {
    let (_d, db, ix) = setup(5);
    let svc = SearchService::open(ContentDb::open(&db).unwrap().connection(), &ix).unwrap();
    assert!(matches!(
        svc.find(&request("   ", Mode::Exact)).unwrap_err(),
        SearchServiceError::Query(_)
    ));
}

#[test]
fn the_service_can_be_shared_between_threads() {
    fn shared<T: Send + Sync>() {}
    shared::<SearchService>();
}

/// The roots the shipped analyser gives a word.
fn morph_roots(word: &str) -> BTreeSet<u32> {
    Model::shipped()
        .analyse(word)
        .iter()
        .map(|a| a.root)
        .collect()
}

/// Root of the dictionary's (made-up) analysis of the corpus word كتب: its rows are 1 only.
const DICT_ROOT: u32 = 999_999;

/// Two tokens, كتب (rows 0, 2) and في (rows 1, 2, 3; row 2 is "في كتب"). The dictionary analyses كتب with [`DICT_ROOT`] (row 1); the roots
/// the analyser gives كتب and يكتبون have rows 0 and 2. So a root search says which source answered.
fn morph_index() -> MemIndex {
    let mut ix = MemIndex::default();
    ix.add_token(0, "كتب", vec![]);
    ix.add_token(1, "في", vec![]);
    ix.finish();
    ix.token_rows.insert(0, vec![0, 2]);
    ix.token_rows.insert(1, vec![1, 2, 3]);
    ix.keys.insert(DICT_ROOT, vec![0]);
    ix.root_rows.insert(DICT_ROOT, vec![1]);
    for r in morph_roots("كتب").into_iter().chain(morph_roots("يكتبون")) {
        assert_ne!(r, DICT_ROOT);
        ix.root_rows.insert(r, vec![0, 2]);
    }
    ix.analyses.insert(
        "كتب".into(),
        vec![Analysis {
            root: DICT_ROOT,
            mp: 0,
            feats: [0; 6],
        }],
    );
    for (row, ids) in [
        (0u32, vec![0u32]),
        (1, vec![1]),
        (2, vec![1, 0]),
        (3, vec![1]),
    ] {
        let n = ids.len() as u32;
        ix.row_tokens.insert(
            row,
            RowTokens {
                token_ids: ids,
                ends: (1..=n).collect(),
                positions: (1..=n as i32).collect(),
            },
        );
    }
    ix
}

fn root_ids(svc: &SearchService, text: &str) -> Vec<i64> {
    svc.find(&request(text, Mode::Root)).unwrap().ids
}

#[test]
fn a_word_outside_the_corpus_gets_the_analysers_roots() {
    assert!(
        !morph_roots("يكتبون").is_empty(),
        "the analyser knows يكتبون"
    );
    let (_d, db, ix) = setup_with(&morph_index(), 5);
    let svc = SearchService::open(ContentDb::open(&db).unwrap().connection(), &ix).unwrap();
    assert_eq!(root_ids(&svc, "يكتبون"), [10, 12]);
    // a corpus word keeps the dictionary's analyses
    assert_eq!(root_ids(&svc, "كتب"), [11]);
}

#[test]
fn tatweel_invisible_marks_and_persian_letters_change_no_answer() {
    let (_d, db, ix) = setup_with(&morph_index(), 5);
    let svc = SearchService::open(ContentDb::open(&db).unwrap().connection(), &ix).unwrap();
    for (typed, plain) in [
        ("يكتـبون", "يكتبون"),
        ("كـتـب", "كتب"),
        ("كتب\u{200F}", "كتب"),
        ("\u{202B}ك\u{200C}تب\u{202C}", "كتب"),
    ] {
        assert_eq!(root_ids(&svc, typed), root_ids(&svc, plain), "{typed}");
    }
    let mut phrase = request("في\u{00A0}كتب", Mode::Exact);
    phrase.combine = Combine::Phrase;
    assert_eq!(svc.find(&phrase).unwrap().ids, [12]);
    // ی (Persian) for ي: the exact word يكتبون is in no row, but the root search reads it as the Arabic word
    assert_eq!(root_ids(&svc, "یكتبون"), root_ids(&svc, "يكتبون"));
}

#[test]
fn a_vocalised_corpus_word_keeps_the_dictionarys_analyses() {
    let (_d, db, ix) = setup_with(&morph_index(), 5);
    let svc = SearchService::open(ContentDb::open(&db).unwrap().connection(), &ix).unwrap();
    // not the analyser's roots (rows 0 and 2), which a vocalised word used to get
    assert_eq!(root_ids(&svc, "كَتَبَ"), [11]);
    assert_eq!(root_ids(&svc, "كَتَبَ"), root_ids(&svc, "كتب"));
}

/// [`setup`] with book 3, a service book the index does not hold: its leaves 50 and 52 (texts with markup, packed
/// as the real data's) and 51, not a leaf.
fn setup_with_service_book() -> (tempfile::TempDir, std::path::PathBuf, std::path::PathBuf) {
    use talib_core::text::{Dictionary, TextCodec};
    let (dir, db, ix) = setup(5);
    let conn = Connection::open(&db).unwrap();
    let raw = "قال الشارح في الكتاب ".repeat(8).into_bytes();
    let mut codec = TextCodec::new(&Dictionary::from_bytes(raw.clone())).unwrap();
    conn.execute(
        "INSERT INTO _dict (tbl, col, version, sha256, bytes) VALUES ('node', 'content', 1, '', ?1)",
        [&raw],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO book (id, title, kind) VALUES (3, 'الشرح', 1)",
        [],
    )
    .unwrap();
    for (id, leaf, text) in [
        (50, 1, "<مسألة>قال الشارح: كتاب في الأدب</مسألة>"),
        (51, 0, "كتاب"),
        (52, 1, "وفي البيت &quot;كاتب&quot;"),
    ] {
        conn.execute(
            "INSERT INTO node (id, book_id, parent_id, sibling_ord, is_leaf, is_paragraph, content, part_num, page_num)
             VALUES (?1, 3, 0, ?1, ?2, 1, ?3, 2, ?1)",
            params![id, leaf, codec.encode(text).unwrap()],
        )
        .unwrap();
    }
    drop(conn);
    (dir, db, ix)
}

// a service book is searched in its own texts (its leaves), with the engine's modes; the hadith books by the index,
// and a search of all the books is a search of the index's (the hadith books), as before
#[test]
fn a_service_book_is_searched_by_reading_its_passages() {
    let (_d, db, ix) = setup_with_service_book();
    let db = ContentDb::open(&db).unwrap();
    let conn = db.connection();
    let svc = SearchService::open(conn, &ix).unwrap();
    let in_books = |text: &str, mode, books: Option<Vec<i64>>| {
        let mut req = request(text, mode);
        req.book_ids = books;
        svc.find_in(conn, &req).unwrap().ids
    };
    assert_eq!(in_books("كتاب", Mode::Exact, Some(vec![3])), [50]);
    // root كتب: كتاب and كاتب, tokens of the index, in leaves 50 and 52
    assert_eq!(in_books("كتب", Mode::Root, Some(vec![3])), [50, 52]);
    assert_eq!(in_books("الشارح", Mode::Exact, Some(vec![3])), [50]);
    // with a hadith book: both, in id order
    assert_eq!(in_books("كتب", Mode::Root, Some(vec![3, 2])), [13, 50, 52]);
    assert_eq!(in_books("كتب", Mode::Root, None), [10, 11, 12, 13]);
    assert_eq!(in_books("كتب", Mode::Root, Some(vec![])), [0_i64; 0]);
    // a book that is not there finds nothing; a query without words is still refused
    assert_eq!(in_books("كتب", Mode::Root, Some(vec![77])), [0_i64; 0]);
    let mut blank = request(" ", Mode::Exact);
    blank.book_ids = Some(vec![3]);
    assert!(matches!(
        svc.find_in(conn, &blank).unwrap_err(),
        SearchServiceError::Query(_)
    ));
}

// the nearest search counts and orders the texts of the index and of a service book together
#[test]
fn the_nearest_texts_of_a_service_book_and_of_the_index_are_one_list() {
    let (_d, db, ix) = setup_with_service_book();
    let db = ContentDb::open(&db).unwrap();
    let conn = db.connection();
    let svc = SearchService::open(conn, &ix).unwrap();
    let mut req = request("الشارح كتاب", Mode::Exact);
    req.combine = Combine::Nearest;
    req.book_ids = Some(vec![3, 2, 1]);
    // 50 "قال الشارح: كتاب في الأدب"; كتاب alone in 12 and 13
    let found = svc.find_in(conn, &req).unwrap();
    assert_eq!(found.ids, [50, 12, 13]);
    let counts: Vec<usize> = found.tiers.iter().map(|t| t.count).collect();
    assert_eq!(counts, [1, 0, 2]);
    // as a criterion: all the words, in id order
    assert_eq!(svc.matching_in(conn, &req).unwrap(), [50]);
    req.text = "كتاب الشارح".into();
    assert_eq!(svc.matching_in(conn, &req).unwrap(), [50]);
    assert_eq!(svc.find_in(conn, &req).unwrap().tiers[1].count, 1);
}
