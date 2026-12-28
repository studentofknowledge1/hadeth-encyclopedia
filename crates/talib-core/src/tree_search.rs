//! What is typed looked for in a whole tree of المعاجم والفهارس, in every level of it, not only in those opened: each
//! item found comes with the items above it, so that it is seen where it is and the tree can be opened at it. The
//! match is the one of every filter of the app ([`crate::filter`]): the letters folded, each word typed in the label.
//!
//! The labels of a tree are read once and kept ([`TreeNames`]): the chains have 797,473 items, whose 26,419 names are
//! folded and looked in once each.

use std::collections::HashMap;

use rusqlite::Connection;

use crate::filter::{Needle, fold, forms};
use crate::trees::{self, Item, Tree};

/// An item above another, from the root down.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
#[schema(as = TreeStep)]
pub struct Step {
    pub id: i64,
    pub label: String,
    /// the narrator it is (the tree of the chains)
    pub rawy_id: Option<i64>,
}

/// An item found, and where it is.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
#[schema(as = TreeHit)]
pub struct Hit {
    pub item: Item,
    /// the items above it, the root first (none for a root)
    pub above: Vec<Step>,
}

/// The items found: how many in all, and those of the page asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
#[schema(as = TreeHits)]
pub struct Hits {
    pub total: usize,
    /// the word they were found by when nothing holds the one typed: the same without the article, a letter joined
    /// before it or the hamza at its end («الجعظري»: «جعظري»)
    pub found_as: Option<String>,
    pub hits: Vec<Hit>,
}

/// No item above (a root), no narrator.
const NONE: u32 = u32::MAX;

/// An item: its label by its place among the names, the item above it by its place among the items, how deep it is.
#[derive(Debug)]
struct Node {
    id: i64,
    name: u32,
    above: u32,
    /// [`NONE`] for an item that is no narrator
    narrator: u32,
    depth: u16,
}

/// The labels of a tree, folded once, and where each item is.
#[derive(Debug)]
pub struct TreeNames {
    tree: Tree,
    /// in id order
    nodes: Vec<Node>,
    /// each label once: as written, and folded
    names: Vec<(Box<str>, Box<str>)>,
}

impl TreeNames {
    /// Reads the labels of a tree.
    ///
    /// # Errors
    /// [`rusqlite::Error`] when reading fails.
    pub fn read(conn: &Connection, tree: Tree) -> rusqlite::Result<Self> {
        let mut nodes = Vec::new();
        let mut parents = Vec::new();
        let mut names: Vec<(Box<str>, Box<str>)> = Vec::new();
        let mut known: HashMap<Box<str>, u32> = HashMap::new();
        trees::for_each_item(conn, tree, |id, label, parent, narrator| {
            let label = label.trim();
            let name = known.get(label).copied().unwrap_or_else(|| {
                let at = u32::try_from(names.len()).unwrap_or(NONE);
                names.push((label.into(), fold(label).into()));
                known.insert(label.into(), at);
                at
            });
            nodes.push(Node {
                id,
                name,
                above: NONE,
                narrator: narrator.and_then(|n| u32::try_from(n).ok()).unwrap_or(NONE),
                depth: 0,
            });
            parents.push(parent);
        })?;
        for (i, parent) in parents.into_iter().enumerate() {
            // an item whose parent is not in the tree is a root of it ([`trees::children`])
            if let Ok(at) = nodes.binary_search_by_key(&parent, |n| n.id)
                && at != i
            {
                nodes[i].above = u32::try_from(at).unwrap_or(NONE);
            }
        }
        for i in 0..nodes.len() {
            nodes[i].depth = u16::try_from(above(&nodes, i).count()).unwrap_or(u16::MAX);
        }
        Ok(Self { tree, nodes, names })
    }

    /// The items whose label holds every word typed: the closest to what was typed first ([`Needle::rank`]), of those
    /// equally close the ones higher in the tree (a chain's Companion before those far down the chains), then in the
    /// tree's order; `limit` of them from `offset`, and how many there are. A blank finds none. What no label holds is
    /// looked for as an index may have it ([`forms`]), said in the answer.
    ///
    /// # Errors
    /// [`rusqlite::Error`] when the items found cannot be read.
    pub fn find(
        &self,
        conn: &Connection,
        typed: &str,
        offset: usize,
        limit: usize,
    ) -> rusqlite::Result<Hits> {
        self.looked(conn, typed, false, offset, limit)
    }

    /// The items that are the word itself, or the word as an index may have it ([`forms`]): what a word met in a text
    /// means, where a label that only holds its letters would be another word.
    ///
    /// # Errors
    /// As [`Self::find`].
    pub fn word(&self, conn: &Connection, word: &str, limit: usize) -> rusqlite::Result<Hits> {
        self.looked(conn, word, true, 0, limit)
    }

    /// `itself`: only the labels that are what is typed, whole.
    fn looked(
        &self,
        conn: &Connection,
        typed: &str,
        itself: bool,
        offset: usize,
        limit: usize,
    ) -> rusqlite::Result<Hits> {
        let needle = Needle::new(typed);
        if needle.is_empty() {
            return Ok(Hits::default());
        }
        let ranked = |needle: &Needle, whole: bool| -> Option<Vec<Option<u8>>> {
            let rank = |f: &str| {
                let rank = if whole {
                    needle.rank_whole(f)
                } else {
                    needle.rank(f)
                };
                rank.filter(|&r| r == 0 || !itself)
            };
            let ranks: Vec<_> = self.names.iter().map(|(_, f)| rank(f)).collect();
            ranks.iter().any(Option::is_some).then_some(ranks)
        };
        let near = || {
            forms(typed)
                .into_iter()
                .find_map(|(form, whole)| Some((ranked(&Needle::new(&form), whole)?, Some(form))))
        };
        let Some((ranks, found_as)) = ranked(&needle, false).map(|r| (r, None)).or_else(near)
        else {
            return Ok(Hits::default());
        };
        let mut found: Vec<(u8, u16, usize)> = self
            .nodes
            .iter()
            .enumerate()
            .filter_map(|(i, n)| Some((ranks[n.name as usize]?, n.depth, i)))
            .collect();
        found.sort_unstable();
        let page: Vec<usize> = found
            .iter()
            .skip(offset)
            .take(limit)
            .map(|(.., i)| *i)
            .collect();
        let ids: Vec<i64> = page.iter().map(|&i| self.nodes[i].id).collect();
        let items = trees::items(conn, self.tree, &ids)?;
        let hits = items
            .into_iter()
            .filter_map(|item| {
                let at = page[ids.iter().position(|&id| id == item.id)?];
                let mut above: Vec<Step> = above(&self.nodes, at).map(|i| self.step(i)).collect();
                above.reverse();
                Some(Hit { item, above })
            })
            .collect();
        Ok(Hits {
            total: found.len(),
            found_as,
            hits,
        })
    }

    fn step(&self, at: usize) -> Step {
        let n = &self.nodes[at];
        Step {
            id: n.id,
            label: self.names[n.name as usize].0.to_string(),
            rawy_id: (n.narrator != NONE).then(|| i64::from(n.narrator)),
        }
    }
}

/// How deep a walk up goes at most (the data's deepest item has 16 above it): a cycle in it ends there.
const DEEPEST: usize = 64;

/// The items above `at`, the nearest first.
fn above(nodes: &[Node], at: usize) -> impl Iterator<Item = usize> + '_ {
    let up = |i: &usize| (nodes[*i].above != NONE).then(|| nodes[*i].above as usize);
    std::iter::successors(up(&at), up).take(DEEPEST)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn db(rows: &str) -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        crate::schema::Schema::load().create(&conn).unwrap();
        conn.execute_batch(rows).unwrap();
        conn
    }

    fn found(conn: &Connection, tree: Tree, typed: &str) -> Vec<(i64, Vec<i64>)> {
        let hits = TreeNames::read(conn, tree)
            .unwrap()
            .find(conn, typed, 0, 50)
            .unwrap();
        assert_eq!(hits.total, hits.hits.len());
        hits.hits
            .into_iter()
            .map(|h| (h.item.id, h.above.iter().map(|s| s.id).collect()))
            .collect()
    }

    #[test]
    fn every_level_is_looked_in_and_each_item_says_where_it_is() {
        let conn = db(
            "INSERT INTO subject (id, title, parent_id) VALUES (1, 'الحديث الشريف', 0), (2, 'كِتَابُ الْعِلْمِ', 1),
               (3, 'فضل العلم', 2), (4, 'طلب العلمِ', 3), (5, 'كتاب الصلاة', 1);",
        );
        assert_eq!(
            found(&conn, Tree::Subject, "العلم"),
            [(2, vec![1]), (3, vec![1, 2]), (4, vec![1, 2, 3])]
        );
        // without harakat, ta marbuta either way
        assert_eq!(found(&conn, Tree::Subject, "الصلاه"), [(5, vec![1])]);
        assert_eq!(found(&conn, Tree::Subject, " "), []);
        assert_eq!(found(&conn, Tree::Subject, "الزكاة"), []);
    }

    #[test]
    fn the_closest_come_first_then_the_highest_then_the_trees_order() {
        let conn = db(
            "INSERT INTO chain_tree (id, name, parent_id, narrator_id) VALUES (1, 'أنس', 0, 10), (2, 'نافع بن عمر', 1, 11),
               (3, 'نافع', 2, 12), (4, 'ابن عمر', 0, 13), (5, 'نافع', 4, 12), (6, 'نافعة', 0, 14);",
        );
        let ids: Vec<i64> = found(&conn, Tree::Asaned, "نافع")
            .into_iter()
            .map(|(id, _)| id)
            .collect();
        // the whole name (the one higher in the chains first), a name that begins with it, inside a word
        assert_eq!(ids, [5, 3, 2, 6]);
        let names = TreeNames::read(&conn, Tree::Asaned).unwrap();
        let hits = names.find(&conn, "نافع", 1, 1).unwrap();
        assert_eq!((hits.total, hits.hits.len()), (4, 1));
        assert_eq!(hits.hits[0].item.id, 3);
        assert_eq!(hits.hits[0].item.rawy_id, Some(12));
        assert!(hits.hits[0].item.is_leaf);
        let above: Vec<_> = hits.hits[0]
            .above
            .iter()
            .map(|s| (s.label.as_str(), s.rawy_id))
            .collect();
        assert_eq!(above, [("أنس", Some(10)), ("نافع بن عمر", Some(11))]);
    }

    #[test]
    fn a_lexicon_is_looked_in_alone_from_its_own_roots() {
        let conn = db(
            "INSERT INTO lexicon_item (lexicon_id, id, text, parent_id, link_id) VALUES
               (1, 1, 'معجم الغريب والأماكن', 0, -1), (1, 2, 'أ', 1, -1), (1, 3, 'تبك', 2, 0),
               (3, 12963, 'ث', 1, -1), (3, 12965, 'تبوك', 12963, 80002895);",
        );
        assert_eq!(found(&conn, Tree::Lexicon(3), "تب"), [(12965, vec![12963])]);
        assert_eq!(found(&conn, Tree::Lexicon(1), "تب"), [(3, vec![1, 2])]);
        // the letter as it is read, not as the data writes it
        let names = TreeNames::read(&conn, Tree::Lexicon(3)).unwrap();
        assert_eq!(
            names.find(&conn, "تبوك", 0, 1).unwrap().hits[0].above[0].label,
            "ت"
        );
        assert_eq!(names.find(&conn, "ث", 0, 9).unwrap().total, 0);
    }

    #[test]
    fn what_no_label_holds_is_found_without_the_article_or_a_joined_letter_and_said() {
        let conn = db(
            "INSERT INTO lexicon_item (lexicon_id, id, text, parent_id, link_id) VALUES
               (1, 1, 'معجم الغريب', 0, -1), (1, 2, 'جعظر', 1, 0), (1, 3, 'جَعْظَريّ', 2, 5), (1, 4, 'نتدب', 1, 6),
               (1, 5, 'دستور', 1, 7), (1, 6, 'الجهاد', 1, 8), (1, 7, 'جهاد', 1, 9), (1, 8, 'قبا', 1, 10);",
        );
        let names = TreeNames::read(&conn, Tree::Lexicon(1)).unwrap();
        let find = |typed: &str| {
            let hits = names.find(&conn, typed, 0, 9).unwrap();
            assert_eq!(hits.total, hits.hits.len());
            let ids: Vec<i64> = hits.hits.iter().map(|h| h.item.id).collect();
            (ids, hits.found_as)
        };
        assert_eq!(find("الجَعْظَرِيُّ"), (vec![3], Some("جعظري".to_owned())));
        assert_eq!(find("الجعظ"), (vec![2, 3], Some("جعظ".to_owned())));
        assert_eq!(find("قباء"), (vec![8], Some("قبا".to_owned())));
        // found as typed: nothing else is looked for
        assert_eq!(find("الجهاد"), (vec![6], None));
        // a letter that may be the word's own is taken only for a whole word
        assert_eq!(find("بتور"), (vec![], None));
        assert_eq!(find("بنتدب"), (vec![4], Some("نتدب".to_owned())));
        // a word met in a text: the word itself, no label that only holds it
        let word = |w: &str| {
            let hits = names.word(&conn, w, 9).unwrap();
            let ids: Vec<i64> = hits.hits.iter().map(|h| h.item.id).collect();
            (ids, hits.found_as)
        };
        assert_eq!(word("الجعظري"), (vec![3], Some("جعظري".to_owned())));
        assert_eq!(word("الدست"), (vec![], None));
        assert_eq!(word("الجعظ"), (vec![], None));
        assert_eq!(word("جهاد"), (vec![7], None));
    }

    #[test]
    fn a_circle_in_the_data_ends() {
        let conn = db(
            "INSERT INTO subject (id, title, parent_id) VALUES (1, 'أ', 2), (2, 'ب', 1), (3, 'ج', 3);",
        );
        assert_eq!(found(&conn, Tree::Subject, "ج"), [(3, vec![])]);
        assert_eq!(found(&conn, Tree::Subject, "ب")[0].1.len(), DEEPEST);
    }
}
