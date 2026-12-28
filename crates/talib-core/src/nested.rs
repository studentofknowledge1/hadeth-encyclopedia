//! Nested-set numbering of the trees, from `parent_id` and `sibling_ord`: the left and right
//! values the catalog's views give.

use std::collections::HashMap;

use rusqlite::OptionalExtension;

/// One node of a forest to number.
#[derive(Debug, Clone, Copy)]
pub struct TreeNode {
    pub id: i64,
    pub parent: i64,
    /// Position among the siblings; ties are broken by `id`.
    pub ord: i64,
}

/// Numbers a forest depth-first, children in `ord` order, the counter starting at `base`: a node gets its
/// left value on entering and its right value on leaving. A parent that is not in `nodes` (or the node itself)
/// makes a root; roots are ordered like siblings. Returns, in the order of `nodes`, `(left, right)`.
#[must_use]
pub fn nested_set(nodes: &[TreeNode], base: i64) -> Vec<(i64, i64)> {
    let index: HashMap<i64, usize> = nodes.iter().enumerate().map(|(i, n)| (n.id, i)).collect();
    let mut kids: HashMap<i64, Vec<usize>> = HashMap::new();
    let mut roots: Vec<usize> = Vec::new();
    for (i, n) in nodes.iter().enumerate() {
        if n.parent != n.id && index.contains_key(&n.parent) {
            kids.entry(n.parent).or_default().push(i);
        } else {
            roots.push(i);
        }
    }
    let key = |i: &usize| (nodes[*i].ord, nodes[*i].id);
    roots.sort_by_key(key);
    for v in kids.values_mut() {
        v.sort_by_key(key);
    }
    let mut out = vec![(0, 0); nodes.len()];
    let mut counter = base;
    let mut stack: Vec<(usize, bool)> = roots.iter().rev().map(|&i| (i, false)).collect();
    while let Some((i, leaving)) = stack.pop() {
        if leaving {
            out[i].1 = counter;
            counter += 1;
            continue;
        }
        out[i].0 = counter;
        counter += 1;
        stack.push((i, true));
        if let Some(children) = kids.get(&nodes[i].id) {
            stack.extend(children.iter().rev().map(|&c| (c, false)));
        }
    }
    out
}

/// The numbers of a tree table (`id`, `parent_id`, `sibling_ord`), counter from 1: `id -> (left, right)`.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn tree_numbers(
    conn: &rusqlite::Connection,
    table: &str,
) -> rusqlite::Result<HashMap<i64, (i64, i64)>> {
    let nodes: Vec<TreeNode> = conn
        .prepare(&format!(
            "SELECT id, COALESCE(parent_id, 0), COALESCE(sibling_ord, 0) FROM \"{table}\" ORDER BY id"
        ))?
        .query_map([], |r| {
            Ok(TreeNode {
                id: r.get(0)?,
                parent: r.get(1)?,
                ord: r.get(2)?,
            })
        })?
        .collect::<Result<_, _>>()?;
    let numbers = nested_set(&nodes, 1);
    Ok(nodes.iter().map(|n| n.id).zip(numbers).collect())
}

/// The numbers of the text tree of one book (`book.tree_base` for the first value): `node id -> (left, right)`.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn book_numbers(
    conn: &rusqlite::Connection,
    book_id: i64,
) -> rusqlite::Result<HashMap<i64, (i64, i64)>> {
    // an unknown book starts at 1; a failing query is an error, not wrong numbers
    let base: i64 = conn
        .query_row(
            "SELECT COALESCE(tree_base, 1) FROM book WHERE id = ?1",
            [book_id],
            |r| r.get(0),
        )
        .optional()?
        .unwrap_or(1);
    let nodes: Vec<TreeNode> = conn
        .prepare("SELECT id, COALESCE(parent_id, 0), COALESCE(sibling_ord, 0) FROM node WHERE book_id = ?1 ORDER BY id")?
        .query_map([book_id], |r| {
            Ok(TreeNode {
                id: r.get(0)?,
                parent: r.get(1)?,
                ord: r.get(2)?,
            })
        })?
        .collect::<Result<_, _>>()?;
    let numbers = nested_set(&nodes, base);
    Ok(nodes.iter().map(|n| n.id).zip(numbers).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(id: i64, parent: i64, ord: i64) -> TreeNode {
        TreeNode { id, parent, ord }
    }

    #[test]
    fn numbers_a_small_tree() {
        // 1 -> (2 -> 4, 3)
        let nodes = [n(1, 0, 1), n(2, 1, 1), n(3, 1, 2), n(4, 2, 1)];
        assert_eq!(nested_set(&nodes, 1), vec![(1, 8), (2, 5), (6, 7), (3, 4)]);
    }

    #[test]
    fn sibling_order_decides_not_input_order() {
        let nodes = [n(3, 1, 2), n(2, 1, 1), n(1, 0, 1)];
        assert_eq!(nested_set(&nodes, 0), vec![(3, 4), (1, 2), (0, 5)]);
    }

    #[test]
    fn a_parent_outside_the_forest_makes_a_root() {
        let nodes = [n(10, 99, 1), n(11, 10, 1), n(12, 98, 2)];
        let r = nested_set(&nodes, 1);
        assert_eq!(r, vec![(1, 4), (2, 3), (5, 6)]);
    }

    #[test]
    fn a_node_that_is_its_own_parent_is_a_root() {
        assert_eq!(nested_set(&[n(5, 5, 1)], 1), vec![(1, 2)]);
    }

    #[test]
    fn empty_forest() {
        assert!(nested_set(&[], 1).is_empty());
    }
}
