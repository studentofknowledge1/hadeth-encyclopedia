//! Chains of narrators (isnad): the chains of a hadith, a chain's narrators, and finding a chain by its narrators.

use rusqlite::{Connection, OptionalExtension, params_from_iter};

/// A chain of narrators.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct Isnad {
    pub id: i64,
    /// How many hadiths have this chain (stored in the data).
    pub hadiths_count: Option<i64>,
    /// The narrators in order: the Companion first, the compiler last.
    pub narrators: Vec<i64>,
    /// The type codes of the chain in order.
    pub types: Vec<i64>,
}

/// A chain with its narrators and types.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn isnad(conn: &Connection, id: i64) -> rusqlite::Result<Option<Isnad>> {
    let head: Option<Option<i64>> = conn
        .query_row("SELECT hadiths_count FROM isnad WHERE id = ?1", [id], |r| {
            r.get(0)
        })
        .optional()?;
    let Some(hadiths_count) = head else {
        return Ok(None);
    };
    let list = |sql: &str| -> rusqlite::Result<Vec<i64>> {
        conn.prepare(sql)?.query_map([id], |r| r.get(0))?.collect()
    };
    Ok(Some(Isnad {
        id,
        hadiths_count,
        narrators: list("SELECT narrator_id FROM isnad_narrator WHERE isnad_id = ?1 ORDER BY pos")?,
        types: list("SELECT type_id FROM isnad_type_item WHERE isnad_id = ?1 ORDER BY pos")?,
    }))
}

/// A chain as a hadith's list of chains shows it: the id and the narrators (the types are left out: neither the
/// chain tree nor the services panel reads them).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct Chain {
    pub id: i64,
    /// The narrators in order: the Companion first, the compiler last.
    pub narrators: Vec<i64>,
}

/// The chains of a hadith, by id; a chain without narrators is listed with none. One query, where a chain cost three
/// prepared statements (2,000 for the takhreej tree of a hadith with 674 hadiths).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn isnads_of_hadith(conn: &Connection, hadith_id: i64) -> rusqlite::Result<Vec<Chain>> {
    let mut stmt = conn.prepare_cached(
        "SELECT i.id, n.narrator_id FROM (SELECT DISTINCT isnad_id FROM hadith_isnad WHERE hadith_id = ?1) h
         JOIN isnad i ON i.id = h.isnad_id LEFT JOIN isnad_narrator n ON n.isnad_id = i.id
         ORDER BY i.id, n.pos",
    )?;
    let mut rows = stmt.query([hadith_id])?;
    let mut out: Vec<Chain> = Vec::new();
    while let Some(r) = rows.next()? {
        let (id, narrator): (i64, Option<i64>) = (r.get(0)?, r.get(1)?);
        match out.last_mut() {
            Some(c) if c.id == id => {}
            _ => out.push(Chain {
                id,
                narrators: Vec::new(),
            }),
        }
        if let (Some(n), Some(c)) = (narrator, out.last_mut()) {
            c.narrators.push(n);
        }
    }
    Ok(out)
}

/// The hadith that have a chain starting with `narrators` in order (the companion first), ascending.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn hadith_of_chain_prefix(conn: &Connection, narrators: &[i64]) -> rusqlite::Result<Vec<i64>> {
    if narrators.is_empty() {
        return Ok(Vec::new());
    }
    let mut sql = String::from("SELECT DISTINCT hi.hadith_id FROM isnad_narrator a1");
    for i in 2..=narrators.len() {
        sql.push_str(&format!(
            " JOIN isnad_narrator a{i} ON a{i}.isnad_id = a1.isnad_id AND a{i}.pos = {i} AND a{i}.narrator_id = ?{i}"
        ));
    }
    sql.push_str(" JOIN hadith_isnad hi ON hi.isnad_id = a1.isnad_id WHERE a1.pos = 1 AND a1.narrator_id = ?1 ORDER BY 1");
    conn.prepare(&sql)?
        .query_map(params_from_iter(narrators.iter()), |r| r.get(0))?
        .collect()
}

/// How far a chain tree reaches: the hadith's own chains, or the chains of every hadith that shares a takhreej group
/// with it (the hadith's chains across the books).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreeScope {
    Hadith,
    Takhreej,
}

/// One narrator of a chain tree. The nodes are in depth-first order, a node's children by the most chains first.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct TreeNode {
    pub narrator: i64,
    /// The node it hears from (the one nearer the Companion); none for a chain's first narrator.
    pub parent: Option<usize>,
    /// How many chains pass through it (a chain of two hadiths counts twice).
    pub chains: usize,
    /// The hadiths whose chain ends here: the compiler's own hadith, in his book.
    pub ends: Vec<i64>,
    /// On a chain of the hadith the tree was asked for.
    pub own: bool,
    /// The link into this node (from its parent, or from the Prophet for a chain's first narrator) as the data marks
    /// it cut, on some of the chains through it; none when no chain is marked.
    pub cut: Option<Cut>,
}

/// A link of a chain the data marks cut (`isnad_relation`): المرسل, the Successor who names no Companion, the link
/// above him; المعلق, the compiler who drops the start of his chain, the link into him.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CutKind {
    Mursal,
    Muallaq,
}

/// A cut link and how many of the chains through it are marked so.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct Cut {
    pub kind: CutKind,
    pub chains: usize,
}

const MURSAL: i64 = 100;
const MUALLAQ: i64 = 101;

/// The cut links of a hadith's chains: (chain, narrator the cut link leads into, kind). The relation names the
/// narrators concerned: the mursal narrator alone, or the compiler with the narrator he hangs his chain on; the link
/// is the one into the later of them in the chain.
fn cuts_of_hadith(
    conn: &Connection,
    hadith_id: i64,
) -> rusqlite::Result<Vec<(i64, Vec<i64>, CutKind)>> {
    let mut stmt = conn.prepare_cached(
        "SELECT r.id, r.isnad_id, r.relation_type_id, rn.narrator_id FROM isnad_relation r
         JOIN isnad_relation_narrator rn ON rn.relation_id = r.id
         WHERE r.hadith_id = ?1 AND r.relation_type_id IN (100, 101) ORDER BY r.id, rn.pos",
    )?;
    let mut out: Vec<(i64, i64, Vec<i64>, CutKind)> = Vec::new();
    let mut rows = stmt.query([hadith_id])?;
    while let Some(r) = rows.next()? {
        let (id, isnad, ty, narrator): (i64, i64, i64, i64) =
            (r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?);
        let kind = match ty {
            MURSAL => CutKind::Mursal,
            MUALLAQ => CutKind::Muallaq,
            _ => continue,
        };
        match out.last_mut() {
            Some(last) if last.0 == id => last.2.push(narrator),
            _ => out.push((id, isnad, vec![narrator], kind)),
        }
    }
    Ok(out
        .into_iter()
        .map(|(_, isnad, named, kind)| (isnad, named, kind))
        .collect())
}

/// A narrator as the tree shows him.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct TreeNarrator {
    pub id: i64,
    pub name: Option<String>,
    pub short_name: Option<String>,
    pub rank_ibn_hajar: Option<String>,
    pub rank_dhahabi: Option<String>,
    pub tabaqa: Option<String>,
    pub death_year: Option<String>,
    /// The grade read from Ibn Hajar's words (al-Dhahabi's where Ibn Hajar has none).
    pub grade: crate::taqrib::Verdict,
}

/// A hadith at the end of a chain: its book, number (the printed edition's, else the encyclopedia's own), part and
/// page, as it is cited.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct TreeEnd {
    pub hadith: i64,
    pub book: i64,
    pub title: String,
    pub number: Option<String>,
    pub part: Option<i64>,
    pub page: Option<i64>,
}

/// The chains of a hadith, or of its takhreej, merged into one tree from the Companion down to the compilers: a
/// narrator is one node under the same path; the placeholders of an unnamed narrator (ids 0 and 1) are never merged,
/// being nobody in particular.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct ChainTree {
    pub hadiths: usize,
    pub chains: usize,
    pub nodes: Vec<TreeNode>,
    pub narrators: Vec<TreeNarrator>,
    pub ends: Vec<TreeEnd>,
}

/// The placeholder narrators: «[راو لم نهتد إلى تعيينه]» and «[راو لم نقف له على ترجمة]».
const UNNAMED: [i64; 2] = [0, 1];

/// The chain tree of a hadith (see [`ChainTree`]).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn chain_tree(
    conn: &Connection,
    hadith_id: i64,
    scope: TreeScope,
) -> rusqlite::Result<ChainTree> {
    let mut hadiths = match scope {
        TreeScope::Hadith => Vec::new(),
        TreeScope::Takhreej => crate::takhreej::hadiths_sharing_a_group(conn, hadith_id)?,
    };
    if !hadiths.contains(&hadith_id) {
        hadiths.insert(0, hadith_id);
    }
    // the merge: a node per (parent, narrator); children kept in first-seen order, sorted at the end
    struct Building {
        narrator: i64,
        parent: Option<usize>,
        chains: usize,
        ends: Vec<i64>,
        own: bool,
        children: Vec<usize>,
        cut: Option<Cut>,
    }
    let mut built: Vec<Building> = Vec::new();
    let mut roots: Vec<usize> = Vec::new();
    let mut index: std::collections::HashMap<(Option<usize>, i64), usize> =
        std::collections::HashMap::new();
    let mut chains = 0;
    for &h in &hadiths {
        let cuts = cuts_of_hadith(conn, h)?;
        for chain in isnads_of_hadith(conn, h)? {
            if chain.narrators.is_empty() {
                continue;
            }
            chains += 1;
            // the position of the narrator each cut link of this chain leads into
            let cut_at: Vec<(usize, CutKind)> = cuts
                .iter()
                .filter(|(isnad, _, _)| *isnad == chain.id)
                .filter_map(|(_, named, kind)| {
                    named
                        .iter()
                        .filter_map(|n| chain.narrators.iter().position(|m| m == n))
                        .max()
                        .map(|at| (at, *kind))
                })
                .collect();
            let mut parent = None;
            for (pos, &n) in chain.narrators.iter().enumerate() {
                let known = if UNNAMED.contains(&n) {
                    None
                } else {
                    index.get(&(parent, n)).copied()
                };
                let at = known.unwrap_or_else(|| {
                    built.push(Building {
                        narrator: n,
                        parent,
                        chains: 0,
                        ends: Vec::new(),
                        own: false,
                        children: Vec::new(),
                        cut: None,
                    });
                    let at = built.len() - 1;
                    match parent {
                        Some(p) => built[p].children.push(at),
                        None => roots.push(at),
                    }
                    if !UNNAMED.contains(&n) {
                        index.insert((parent, n), at);
                    }
                    at
                });
                built[at].chains += 1;
                built[at].own |= h == hadith_id;
                if let Some(&(_, kind)) = cut_at.iter().find(|(p, _)| *p == pos) {
                    let c = built[at].cut.get_or_insert(Cut { kind, chains: 0 });
                    c.chains += 1;
                }
                parent = Some(at);
            }
            if let Some(last) = parent
                && !built[last].ends.contains(&h)
            {
                built[last].ends.push(h);
            }
        }
    }
    // depth first, the most chains first (a stable sort: equal counts in the order first seen)
    let by_weight = |list: &mut Vec<usize>, built: &[Building]| {
        list.sort_by_key(|&i| std::cmp::Reverse(built[i].chains))
    };
    by_weight(&mut roots, &built);
    let mut order = Vec::with_capacity(built.len());
    let mut stack: Vec<usize> = roots.into_iter().rev().collect();
    while let Some(i) = stack.pop() {
        order.push(i);
        let mut kids = std::mem::take(&mut built[i].children);
        by_weight(&mut kids, &built);
        stack.extend(kids.into_iter().rev());
    }
    let mut new_at = vec![0; built.len()];
    for (k, &i) in order.iter().enumerate() {
        new_at[i] = k;
    }
    let nodes: Vec<TreeNode> = order
        .iter()
        .map(|&i| {
            let b = &built[i];
            TreeNode {
                narrator: b.narrator,
                parent: b.parent.map(|p| new_at[p]),
                chains: b.chains,
                ends: b.ends.clone(),
                own: b.own,
                cut: b.cut,
            }
        })
        .collect();
    let mut ids: Vec<i64> = nodes.iter().map(|n| n.narrator).collect();
    ids.sort_unstable();
    ids.dedup();
    let narrators = tree_narrators(conn, &ids)?;
    let mut end_ids: Vec<i64> = nodes.iter().flat_map(|n| n.ends.iter().copied()).collect();
    end_ids.sort_unstable();
    end_ids.dedup();
    let ends = tree_ends(conn, &end_ids)?;
    Ok(ChainTree {
        hadiths: hadiths.len(),
        chains,
        nodes,
        narrators,
        ends,
    })
}

fn tree_narrators(conn: &Connection, ids: &[i64]) -> rusqlite::Result<Vec<TreeNarrator>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, short_name, rank_ibn_hajar, rank_dhahabi, tabaqa, death_year FROM narrator WHERE id = ?1",
    )?;
    let mut out = Vec::with_capacity(ids.len());
    for &id in ids {
        out.extend(
            stmt.query_row([id], |r| {
                let (rank_ibn_hajar, rank_dhahabi, tabaqa): (
                    Option<String>,
                    Option<String>,
                    Option<String>,
                ) = (
                    crate::taqrib::his_words(id, r.get(3)?),
                    r.get(4)?,
                    r.get(5)?,
                );
                let grade = crate::taqrib::verdict_for(
                    r.get(0)?,
                    rank_ibn_hajar.as_deref(),
                    rank_dhahabi.as_deref(),
                    tabaqa.as_deref(),
                );
                Ok(TreeNarrator {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    short_name: r.get(2)?,
                    rank_ibn_hajar,
                    rank_dhahabi,
                    tabaqa,
                    death_year: r.get(6)?,
                    grade,
                })
            })
            .optional()?,
        );
    }
    // a compiler without a grade there: his entry in Lisan al-Mizan or the Siyar
    for n in &mut out {
        n.grade = crate::taqrib::or_from_biography(conn, n.id, n.grade)?;
    }
    Ok(out)
}

fn tree_ends(conn: &Connection, ids: &[i64]) -> rusqlite::Result<Vec<TreeEnd>> {
    let mut stmt = conn.prepare(
        "SELECT n.id, n.book_id, b.title, coalesce(nullif(trim(h.numbering_print1), ''), h.numbering_original),
                n.part_num, n.page_num
         FROM node n JOIN book b ON b.id = n.book_id
         LEFT JOIN hadith h ON h.node_id = n.id WHERE n.id = ?1",
    )?;
    let mut out = Vec::with_capacity(ids.len());
    for &id in ids {
        out.extend(
            stmt.query_row([id], |r| {
                Ok(TreeEnd {
                    hadith: r.get(0)?,
                    book: r.get(1)?,
                    title: r.get(2)?,
                    number: r.get(3)?,
                    part: r.get(4)?,
                    page: r.get(5)?,
                })
            })
            .optional()?,
        );
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two books: hadith 10 (book 1) and 20, 21 (book 2) share takhreej group 7; 30 is alone.
    /// Chains (Companion first): 10: 1000 → 1001 → 1002 → 1003 (the compiler of book 1);
    /// 20: 1000 → 1001 → 1004 → 1005; 21: 1000 → 1001 → 1004 → 1005 and 1000 → 0 → 1005 (an unnamed narrator);
    /// 30: 1000 → 1001 → 1002 → 1003.
    fn db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        crate::schema::Schema::load().create(&conn).unwrap();
        conn.execute_batch(
            "INSERT INTO author (id, name, short_name, death_year) VALUES (1, 'a', 'a', 100);
             INSERT INTO book (id, title, author_id) VALUES (1, 'الأول', 1), (2, 'الثاني', 1);
             INSERT INTO node (id, book_id, parent_id, sibling_ord, is_leaf, is_paragraph, part_num, page_num) VALUES
               (10, 1, 0, 1, 1, 1, 1, 4), (20, 2, 0, 1, 1, 1, 2, 15), (21, 2, 0, 2, 1, 1, NULL, NULL),
               (30, 1, 0, 2, 1, 1, 1, 5);
             INSERT INTO hadith (node_id, numbering_original, numbering_print1) VALUES
               (10, '1', NULL), (20, '9', '5'), (21, '6', ' '), (30, '2', NULL);
             INSERT INTO takhreej (hadith_id, seq, group_id) VALUES (10, 1, 7), (20, 1, 7), (21, 1, 7), (30, 1, 8);
             INSERT INTO narrator (id, name, short_name, rank_ibn_hajar) VALUES
               (0, '[راو لم نهتد إلى تعيينه]', NULL, NULL), (1000, 'الصحابي', 'صحابي', 'صحابي'),
               (1001, 'التابعي', NULL, 'ثقة'), (1002, 'ب', NULL, NULL), (1003, 'مصنف أ', NULL, NULL),
               (1004, 'ج', NULL, 'صدوق'), (1005, 'مصنف ب', NULL, NULL);
             INSERT INTO isnad (id, hadiths_count) VALUES (1, 2), (2, 2), (3, 1);
             INSERT INTO isnad_narrator (isnad_id, pos, narrator_id) VALUES
               (1, 1, 1000), (1, 2, 1001), (1, 3, 1002), (1, 4, 1003),
               (2, 1, 1000), (2, 2, 1001), (2, 3, 1004), (2, 4, 1005),
               (3, 1, 1000), (3, 2, 0), (3, 3, 1005);
             INSERT INTO hadith_isnad (hadith_id, isnad_id, isnad_kind, tahdith_chain_id) VALUES
               (10, 1, 0, 0), (20, 2, 0, 0), (21, 2, 0, 0), (21, 3, 0, 0), (30, 1, 0, 0);",
        )
        .unwrap();
        conn
    }

    /// A node as the tests compare it: narrator, parent, chains, ends, own.
    type Shape = (i64, Option<usize>, usize, Vec<i64>, bool);

    fn shape(t: &ChainTree) -> Vec<Shape> {
        t.nodes
            .iter()
            .map(|n| (n.narrator, n.parent, n.chains, n.ends.clone(), n.own))
            .collect()
    }

    // a chain with its narrators and its types, each in its order, whatever the order of the rows; none for a missing id
    #[test]
    fn a_chain_is_read_with_its_narrators_and_types_in_order() {
        let conn = db();
        conn.execute_batch(
            "INSERT INTO isnad_type_item (isnad_id, pos, type_id) VALUES (3, 2, 9), (3, 1, 4);",
        )
        .unwrap();
        let i = isnad(&conn, 3).unwrap().unwrap();
        assert_eq!(
            (i.id, i.hadiths_count, i.narrators, i.types),
            (3, Some(1), vec![1000, 0, 1005], vec![4, 9])
        );
        assert!(isnad(&conn, 99).unwrap().is_none());
    }

    #[test]
    fn the_takhreej_tree_merges_the_chains_from_the_companion_down() {
        let t = chain_tree(&db(), 10, TreeScope::Takhreej).unwrap();
        assert_eq!((t.hadiths, t.chains), (3, 4));
        assert_eq!(
            shape(&t),
            vec![
                (1000, None, 4, vec![], true),
                (1001, Some(0), 3, vec![], true),
                (1004, Some(1), 2, vec![], false),
                (1005, Some(2), 2, vec![20, 21], false),
                (1002, Some(1), 1, vec![], true),
                (1003, Some(4), 1, vec![10], true),
                (0, Some(0), 1, vec![], false),
                (1005, Some(6), 1, vec![21], false),
            ]
        );
        assert_eq!(
            t.narrators.iter().map(|n| n.id).collect::<Vec<_>>(),
            vec![0, 1000, 1001, 1002, 1003, 1004, 1005]
        );
        assert_eq!(t.narrators[2].rank_ibn_hajar.as_deref(), Some("ثقة"));
        assert_eq!(
            t.ends,
            vec![
                TreeEnd {
                    hadith: 10,
                    book: 1,
                    title: "الأول".into(),
                    number: Some("1".into()),
                    part: Some(1),
                    page: Some(4)
                },
                TreeEnd {
                    hadith: 20,
                    book: 2,
                    title: "الثاني".into(),
                    number: Some("5".into()),
                    part: Some(2),
                    page: Some(15)
                },
                TreeEnd {
                    hadith: 21,
                    book: 2,
                    title: "الثاني".into(),
                    number: Some("6".into()),
                    part: None,
                    page: None
                },
            ]
        );
    }

    #[test]
    fn the_links_the_data_marks_cut_are_on_the_nodes_they_lead_into() {
        let conn = db();
        // hadith 21's chain 2 is mursal at its first narrator (cut from the Prophet); chain 3 is mu'allaq: the
        // compiler 1005 hangs it on 0 (the link into 1005 is cut)
        conn.execute_batch(
            "INSERT INTO isnad_relation (id, hadith_id, isnad_id, relation_type_id) VALUES
               (1, 21, 2, 100), (2, 21, 3, 101), (3, 21, 2, 5);
             INSERT INTO isnad_relation_narrator (relation_id, pos, narrator_id) VALUES
               (1, 1, 1000), (2, 1, 0), (2, 2, 1005), (3, 1, 1004);",
        )
        .unwrap();
        let t = chain_tree(&conn, 21, TreeScope::Hadith).unwrap();
        let cut: Vec<(i64, Option<Cut>)> = t.nodes.iter().map(|n| (n.narrator, n.cut)).collect();
        assert_eq!(
            cut,
            vec![
                (
                    1000,
                    Some(Cut {
                        kind: CutKind::Mursal,
                        chains: 1
                    })
                ),
                (1001, None),
                (1004, None),
                (1005, None),
                (0, None),
                (
                    1005,
                    Some(Cut {
                        kind: CutKind::Muallaq,
                        chains: 1
                    })
                ),
            ]
        );
    }

    #[test]
    fn the_hadith_tree_has_its_own_chains_only() {
        let t = chain_tree(&db(), 21, TreeScope::Hadith).unwrap();
        assert_eq!((t.hadiths, t.chains), (1, 2));
        assert!(t.nodes.iter().all(|n| n.own));
        assert_eq!(t.nodes.len(), 6);
        // a hadith with no takhreej group: its own chains, also at the takhreej level
        let alone = chain_tree(&db(), 30, TreeScope::Takhreej).unwrap();
        assert_eq!((alone.hadiths, alone.chains, alone.nodes.len()), (1, 1, 4));
    }

    #[test]
    fn unnamed_narrators_are_never_merged() {
        let conn = db();
        conn.execute_batch(
            "INSERT INTO isnad (id, hadiths_count) VALUES (4, 1);
             INSERT INTO isnad_narrator (isnad_id, pos, narrator_id) VALUES (4, 1, 1000), (4, 2, 0), (4, 3, 1005);
             INSERT INTO hadith_isnad (hadith_id, isnad_id, isnad_kind, tahdith_chain_id) VALUES (20, 4, 0, 0);",
        )
        .unwrap();
        let t = chain_tree(&conn, 10, TreeScope::Takhreej).unwrap();
        assert_eq!(t.nodes.iter().filter(|n| n.narrator == 0).count(), 2);
    }

    #[test]
    fn the_chains_of_a_hadith_are_listed_once_each_by_id() {
        let conn = db();
        // a second row for chain 2, a chain with no narrators, and a row whose chain is missing
        conn.execute_batch(
            "INSERT INTO isnad (id, hadiths_count) VALUES (4, 1);
             INSERT INTO hadith_isnad (hadith_id, isnad_id, isnad_kind, tahdith_chain_id) VALUES
               (21, 2, 1, 0), (21, 4, 0, 0), (21, 9, 0, 0);",
        )
        .unwrap();
        let chains = isnads_of_hadith(&conn, 21).unwrap();
        let got: Vec<(i64, Vec<i64>)> = chains.into_iter().map(|c| (c.id, c.narrators)).collect();
        assert_eq!(
            got,
            vec![
                (2, vec![1000, 1001, 1004, 1005]),
                (3, vec![1000, 0, 1005]),
                (4, vec![]),
            ]
        );
        assert!(isnads_of_hadith(&conn, 99).unwrap().is_empty());
    }

    #[test]
    fn a_hadith_without_chains_has_an_empty_tree() {
        let t = chain_tree(&db(), 99, TreeScope::Takhreej).unwrap();
        assert_eq!(
            (t.hadiths, t.chains, t.nodes.len(), t.ends.len()),
            (1, 0, 0, 0)
        );
    }
}
