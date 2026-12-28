//! The trees of topics and lists: subjects, chains of narrators by type, controversies, expressions, indexes,
//! lexicons. All are read the same way: the children of a node in id order, the node, its descendants.
//! A node is a leaf when no row has it as parent.

use rusqlite::{Connection, params_from_iter};

/// Which tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tree {
    Subject,
    Asaned,
    Controversy,
    Expressions,
    Index,
    /// The types of relations between narrators.
    RelationTypes,
    /// One lexicon (1 غريب, 2 أعلام, 3 بلدان).
    Lexicon(i64),
}

struct Spec {
    table: &'static str,
    label: &'static str,
    /// The label column is compressed text.
    label_z: bool,
    node_id: Option<&'static str>,
    is_colored: Option<&'static str>,
    rawy_id: Option<&'static str>,
    flags: [Option<&'static str>; 4],
    link_id: Option<&'static str>,
    results_count: Option<&'static str>,
    /// The table holds the items of several lexicons (`lexicon_id`): the tree is this lexicon's items.
    lexicon: Option<i64>,
}

fn spec(t: Tree) -> Spec {
    let base = Spec {
        table: "",
        label: "",
        label_z: false,
        node_id: None,
        is_colored: None,
        rawy_id: None,
        flags: [None; 4],
        link_id: None,
        results_count: None,
        lexicon: None,
    };
    match t {
        Tree::Subject => Spec {
            table: "subject",
            label: "title",
            node_id: Some("node_id"),
            is_colored: Some("is_colored"),
            ..base
        },
        Tree::Asaned => Spec {
            table: "chain_tree",
            label: "name",
            rawy_id: Some("narrator_id"),
            flags: [
                Some("is_marfu"),
                Some("is_mawquf"),
                Some("is_maqtu"),
                Some("is_marfu_hukm"),
            ],
            ..base
        },
        Tree::Controversy => Spec {
            table: "controversy_topic",
            label: "text",
            label_z: true,
            node_id: Some("node_id"),
            is_colored: Some("is_colored"),
            ..base
        },
        Tree::Expressions => Spec {
            table: "expression_topic",
            label: "text",
            label_z: true,
            node_id: Some("node_id"),
            is_colored: Some("is_colored"),
            ..base
        },
        Tree::RelationTypes => Spec {
            table: "narrator_relation_type",
            label: "text",
            node_id: Some("node_id"),
            ..base
        },
        Tree::Index => Spec {
            table: "index_kind",
            label: "title",
            ..base
        },
        Tree::Lexicon(l) => Spec {
            table: "lexicon_item",
            label: "text",
            link_id: Some("link_id"),
            results_count: Some("results_count"),
            lexicon: Some(l),
            ..base
        },
    }
}

/// A node of a tree, with the fields the trees have (the others are `None`).
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
#[schema(as = TreeItem)]
pub struct Item {
    pub id: i64,
    pub label: Option<String>,
    pub parent_id: Option<i64>,
    pub is_leaf: bool,
    pub node_id: Option<i64>,
    pub is_colored: Option<bool>,
    pub rawy_id: Option<i64>,
    /// The tree of the chains: marfu, mawquf, maqtu, marfu hukm.
    pub flags: [Option<bool>; 4],
    pub link_id: Option<i64>,
    pub results_count: Option<i64>,
}

fn select_list(s: &Spec) -> String {
    let col = |c: Option<&str>| c.map_or("NULL".to_owned(), |c| format!("x.\"{c}\""));
    let label = if s.label_z {
        format!("t(x.\"{}\")", s.label)
    } else {
        format!("x.\"{}\"", s.label)
    };
    format!(
        "x.id, {label}, x.parent_id, NOT EXISTS (SELECT 1 FROM \"{table}\" y WHERE y.parent_id = x.id{same}), {}, {}, {}, {}, {}, {}, {}, {}, {}",
        col(s.node_id),
        col(s.is_colored),
        col(s.rawy_id),
        col(s.flags[0]),
        col(s.flags[1]),
        col(s.flags[2]),
        col(s.flags[3]),
        col(s.link_id),
        col(s.results_count),
        table = s.table,
        same = if s.lexicon.is_some() {
            " AND y.lexicon_id = x.lexicon_id"
        } else {
            ""
        },
    )
}

/// The headings written wrong in the data: `(lexicon, id, as written, as it should be)`. The letter ت of معجم البلدان
/// is written «ث», as the letter after it: its twelve places are تبالة، تبوك … تيماء. No other heading letter of a
/// lexicon differs from what stands under it (`tests/trees_real.rs`).
const MISWRITTEN: [(i64, i64, &str, &str); 1] = [(3, 12963, "ث", "ت")];

/// What a lexicon's label should be when it is one of [`MISWRITTEN`]; none once the data is corrected.
fn put_right(lexicon: Option<i64>, id: i64, label: &str) -> Option<&'static str> {
    MISWRITTEN
        .iter()
        .find(|(l, i, wrong, _)| lexicon == Some(*l) && id == *i && label.trim() == *wrong)
        .map(|(.., right)| *right)
}

fn item_from(s: &Spec, r: &rusqlite::Row<'_>) -> rusqlite::Result<Item> {
    let id = r.get(0)?;
    let label: Option<String> = r.get(1)?;
    let right = label.as_deref().and_then(|l| put_right(s.lexicon, id, l));
    Ok(Item {
        id,
        label: right.map(str::to_owned).or(label),
        parent_id: r.get(2)?,
        is_leaf: r.get(3)?,
        node_id: r.get(4)?,
        is_colored: r.get(5)?,
        rawy_id: r.get(6)?,
        flags: [r.get(7)?, r.get(8)?, r.get(9)?, r.get(10)?],
        link_id: r.get(11)?,
        results_count: r.get(12)?,
    })
}

/// The children of a node (`parent_id` 0 for the roots), in id order. The lexicons of one title share its row, which is
/// lexicon 1's («معجم الغريب والأماكن»): an item whose parent is of another lexicon is a root of its own, as the
/// letters of معجم البلدان.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn children(conn: &Connection, tree: Tree, parent_id: i64) -> rusqlite::Result<Vec<Item>> {
    let s = spec(tree);
    let sql = format!(
        "SELECT {} FROM \"{}\" x WHERE {} ORDER BY x.id",
        select_list(&s),
        s.table,
        match (s.lexicon, parent_id) {
            (None, _) => "x.parent_id = ?1",
            (Some(_), 0) =>
                "x.lexicon_id = ?2 AND (x.parent_id = ?1 OR NOT EXISTS
                   (SELECT 1 FROM lexicon_item y WHERE y.lexicon_id = ?2 AND y.id = x.parent_id))",
            (Some(_), _) => "x.parent_id = ?1 AND x.lexicon_id = ?2",
        }
    );
    let mut stmt = conn.prepare(&sql)?;
    match s.lexicon {
        Some(l) => stmt
            .query_map([parent_id, l], |r| item_from(&s, r))?
            .collect(),
        None => stmt.query_map([parent_id], |r| item_from(&s, r))?.collect(),
    }
}

/// Of a tree, `(id, label, parent id, narrator id)` of every item in id order: what [`crate::tree_search`] looks in.
/// `each` is given the label as read, so that a label met before costs nothing (797,473 items of the chains bear
/// 26,419 names).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub(crate) fn for_each_item(
    conn: &Connection,
    tree: Tree,
    mut each: impl FnMut(i64, &str, i64, Option<i64>),
) -> rusqlite::Result<()> {
    let s = spec(tree);
    let label = if s.label_z {
        format!("t(x.\"{}\")", s.label)
    } else {
        format!("x.\"{}\"", s.label)
    };
    let narrator = s
        .rawy_id
        .map_or("NULL".to_owned(), |c| format!("x.\"{c}\""));
    let sql = format!(
        "SELECT x.id, {label}, x.parent_id, {narrator} FROM \"{}\" x{} ORDER BY x.id",
        s.table,
        if s.lexicon.is_some() {
            " WHERE x.lexicon_id = ?1"
        } else {
            ""
        },
    );
    let mut stmt = conn.prepare(&sql)?;
    let mut rows = stmt.query(params_from_iter(s.lexicon))?;
    while let Some(r) = rows.next()? {
        let id = r.get(0)?;
        let label = r.get_ref(1)?.as_str_or_null()?.unwrap_or("");
        let right = put_right(s.lexicon, id, label).unwrap_or(label);
        each(
            id,
            right,
            r.get::<_, Option<i64>>(2)?.unwrap_or(0),
            r.get(3)?,
        );
    }
    Ok(())
}

/// Some items of a tree, in the order of `ids` (one that is not there is left out).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub(crate) fn items(conn: &Connection, tree: Tree, ids: &[i64]) -> rusqlite::Result<Vec<Item>> {
    let s = spec(tree);
    let mut stmt = conn.prepare_cached(&format!(
        "SELECT {} FROM \"{}\" x WHERE x.id = ?1{}",
        select_list(&s),
        s.table,
        // its key is of both: by the id alone the whole table is read for each item
        if s.lexicon.is_some() {
            " AND x.lexicon_id = ?2"
        } else {
            ""
        },
    ))?;
    let mut out = Vec::with_capacity(ids.len());
    for id in ids {
        out.extend(
            stmt.query_map(
                params_from_iter([Some(*id), s.lexicon].into_iter().flatten()),
                |r| item_from(&s, r),
            )?
            .collect::<rusqlite::Result<Vec<_>>>()?,
        );
    }
    Ok(out)
}

/// The entries of an index of the given kind, ordered by title; without those that are common words and no
/// men ([`crate::not_names`]).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn index_items(
    conn: &Connection,
    index_id: i64,
) -> rusqlite::Result<Vec<(i64, Option<String>)>> {
    conn.prepare("SELECT id, title FROM index_item WHERE index_id = ?1 ORDER BY title, id")?
        .query_map([index_id], |r| Ok((r.get(0)?, r.get(1)?)))?
        .filter(|item| !matches!(item, Ok((id, _)) if crate::not_names::is_no_man(*id)))
        .collect()
}

/// A kind of index: (id, title, parent id, the tag whose `ربط` is the item).
pub type IndexKind = (i64, Option<String>, Option<i64>, Option<String>);

/// The kinds of index (فهارس: verses, notable people, poetry).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn index_kinds(conn: &Connection) -> rusqlite::Result<Vec<IndexKind>> {
    conn.prepare(
        "SELECT id, title, parent_id, tag FROM index_kind ORDER BY parent_id, sibling_ord, id",
    )?
    .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
    .collect()
}

/// Headings the data links to subjects (30 and 9 of them) though they are no texts: «صيغ» of two geographical lexicons.
const HEADINGS: [i64; 2] = [802_930, 817_875];

/// The last node of the books: the data links some subjects to 18 nodes past it, which are in none of our books.
fn last_node(conn: &Connection) -> rusqlite::Result<i64> {
    conn.prepare_cached("SELECT ifnull(max(id), 0) FROM node")?
        .query_row([], |r| r.get(0))
}

/// Whether a node linked to a subject is a text of the books, as a search counts them; `last`: [`last_node`].
fn is_text(node: i64, last: i64) -> bool {
    node <= last && !HEADINGS.contains(&node)
}

/// The nodes linked to a subject and to those under it, one as often as it is linked.
const HITS_UNDER: &str = "WITH RECURSIVE under(id) AS (
     SELECT id FROM subject WHERE id = ?1
     UNION SELECT s.id FROM subject s JOIN under u ON s.parent_id = u.id)
 SELECT node_id FROM subject_hit WHERE subject_id IN (SELECT id FROM under)";

/// The texts linked to a subject of the topic tree and to the subjects under it: distinct node ids, ascending.
///
/// `IN (SELECT id FROM under)` makes the planner read `ix_subject_hit_subject_id_node_id` for each subject under it
/// (a join scanned all 1,349,213 hits in node order for any subject, 90 ms even for a leaf). `UNION` (not `UNION
/// ALL`) ends the walk on a cycle, which the data does not have. The ids are made distinct and ordered here: for the
/// root (1,349,213 hits, 260,305 nodes) SQLite's temporary b-tree took 370 ms.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn subject_hits(conn: &Connection, subject: i64) -> rusqlite::Result<Vec<i64>> {
    let seen = marked_under(conn, subject)?;
    let mut ids = Vec::with_capacity(count_of(&seen));
    for (at, &word) in (0i64..).step_by(64).zip(&seen) {
        let mut left = word;
        while left != 0 {
            ids.push(at + i64::from(left.trailing_zeros()));
            left &= left - 1;
        }
    }
    Ok(ids)
}

/// How many texts [`subject_hits`] gives.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn subject_hit_count(conn: &Connection, subject: i64) -> rusqlite::Result<usize> {
    marked_under(conn, subject).map(|seen| count_of(&seen))
}

/// The texts under a subject, a bit for each node, set as they are read: they come out distinct and in order without
/// a sort, which took 13 ms of 95 for الفقه, the largest.
fn marked_under(conn: &Connection, subject: i64) -> rusqlite::Result<Vec<u64>> {
    let last = last_node(conn)?;
    let mut hits = conn.prepare_cached(HITS_UNDER)?;
    let mut rows = hits.query([subject])?;
    let mut seen: Vec<u64> = Vec::new();
    while let Some(row) = rows.next()? {
        let node: u32 = row.get(0)?;
        if !is_text(node.into(), last) {
            continue;
        }
        let (word, bit) = (node as usize / 64, 1u64 << (node % 64));
        if word >= seen.len() {
            seen.resize(word + 1, 0);
        }
        seen[word] |= bit;
    }
    Ok(seen)
}

fn count_of(marked: &[u64]) -> usize {
    marked.iter().map(|w| w.count_ones() as usize).sum()
}

/// The texts linked to a subject itself, not to the subjects under it (those are [`subject_hits`]'): distinct
/// node ids, ascending, read in that order from
/// `ix_subject_hit_subject_id_node_id`.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn subject_own_hits(conn: &Connection, subject: i64) -> rusqlite::Result<Vec<i64>> {
    let last = last_node(conn)?;
    conn.prepare_cached(
        "SELECT DISTINCT node_id FROM subject_hit WHERE subject_id = ?1 ORDER BY node_id",
    )?
    .query_map([subject], |r| r.get(0))?
    .filter(|id| !matches!(id, Ok(id) if !is_text(*id, last)))
    .collect()
}

/// A subject of the topic tree: `(id, title, parent id)`.
pub type SubjectRow = (i64, Option<String>, i64);

/// Every subject of the topic tree (21,994 in the real data), each level in id order as [`children`] reads one:
/// what a picker finds a subject among as the person types, and where each sits in the tree.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn subjects(conn: &Connection) -> rusqlite::Result<Vec<SubjectRow>> {
    conn.prepare("SELECT id, title, parent_id FROM subject ORDER BY parent_id, id")?
        .query_map([], |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get::<_, Option<i64>>(2)?.unwrap_or(0),
            ))
        })?
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lexicon_tree_holds_only_that_lexicons_items() {
        let conn = Connection::open_in_memory().unwrap();
        crate::schema::Schema::load().create(&conn).unwrap();
        // item 6 is in both lexicons, under another item in each
        conn.execute_batch(
            "INSERT INTO lexicon_item (lexicon_id, id, text, parent_id, link_id, results_count) VALUES
               (1, 1, 'أ', 0, NULL, 3), (2, 5, 'ب', 0, 7, NULL), (1, 6, 'ج', 1, NULL, NULL), (1, 7, 'هـ', 6, NULL, NULL),
               (2, 9, 'د', 0, NULL, NULL), (2, 6, 'ج', 9, NULL, NULL);",
        )
        .unwrap();
        let got: Vec<(i64, bool, Option<i64>)> = children(&conn, Tree::Lexicon(2), 0)
            .unwrap()
            .iter()
            .map(|i| (i.id, i.is_leaf, i.link_id))
            .collect();
        assert_eq!(got, vec![(5, true, Some(7)), (9, false, None)]);
        let roots: Vec<i64> = children(&conn, Tree::Lexicon(1), 0)
            .unwrap()
            .iter()
            .map(|i| i.id)
            .collect();
        assert_eq!(roots, vec![1]);
        let under: Vec<i64> = children(&conn, Tree::Lexicon(1), 1)
            .unwrap()
            .iter()
            .map(|i| i.id)
            .collect();
        assert_eq!(under, vec![6]);
    }

    #[test]
    fn the_letters_under_another_lexicons_title_are_the_roots_of_their_own() {
        let conn = Connection::open_in_memory().unwrap();
        crate::schema::Schema::load().create(&conn).unwrap();
        // the title is one row, of lexicon 1; the letters of the places hang from it (معجم البلدان was empty)
        conn.execute_batch(
            "INSERT INTO lexicon_item (lexicon_id, id, text, parent_id, link_id) VALUES
               (1, 1, 'معجم الغريب والأماكن', 0, -1), (1, 2, 'أ', 1, -1),
               (3, 12853, 'أ', 1, -1), (3, 12855, 'الأبطح', 12853, 80001371);",
        )
        .unwrap();
        let of = |tree, parent| -> Vec<(i64, bool)> {
            children(&conn, tree, parent)
                .unwrap()
                .iter()
                .map(|i| (i.id, i.is_leaf))
                .collect()
        };
        assert_eq!(of(Tree::Lexicon(3), 0), vec![(12853, false)]);
        assert_eq!(of(Tree::Lexicon(3), 12853), vec![(12855, true)]);
        assert_eq!(of(Tree::Lexicon(1), 0), vec![(1, false)]);
    }

    #[test]
    fn a_letter_written_wrong_in_the_data_is_read_right() {
        let conn = Connection::open_in_memory().unwrap();
        crate::schema::Schema::load().create(&conn).unwrap();
        // the letter ت of the places is written «ث», as the one after it; the same row of another lexicon is not touched
        conn.execute_batch(
            "INSERT INTO lexicon_item (lexicon_id, id, text, parent_id, link_id) VALUES
               (3, 12963, 'ث', 0, -1), (3, 12964, 'تبالة', 12963, 80002825), (3, 12976, 'ث', 0, -1),
               (1, 12963, 'ث', 0, -1);",
        )
        .unwrap();
        let of = |tree| -> Vec<Option<String>> {
            children(&conn, tree, 0)
                .unwrap()
                .into_iter()
                .map(|i| i.label)
                .collect()
        };
        assert_eq!(
            of(Tree::Lexicon(3)),
            [Some("ت".to_owned()), Some("ث".to_owned())]
        );
        assert_eq!(of(Tree::Lexicon(1)), [Some("ث".to_owned())]);
        // a corrected data is left as it is
        conn.execute("UPDATE lexicon_item SET text = 'تـ' WHERE id = 12963", [])
            .unwrap();
        assert_eq!(of(Tree::Lexicon(3))[0].as_deref(), Some("تـ"));
    }

    #[test]
    fn a_tree_without_lexicons_reads_its_children_in_id_order() {
        let conn = Connection::open_in_memory().unwrap();
        crate::schema::Schema::load().create(&conn).unwrap();
        conn.execute_batch(
            "INSERT INTO subject (id, title, parent_id, node_id, is_colored) VALUES
               (3, 'ج', 1, NULL, 0), (2, 'ب', 1, 40, 1), (1, 'أ', 0, NULL, 0), (4, 'د', 2, NULL, 0);",
        )
        .unwrap();
        let got: Vec<(i64, bool, Option<i64>)> = children(&conn, Tree::Subject, 1)
            .unwrap()
            .iter()
            .map(|i| (i.id, i.is_leaf, i.node_id))
            .collect();
        assert_eq!(got, vec![(2, false, Some(40)), (3, true, None)]);
    }
}
