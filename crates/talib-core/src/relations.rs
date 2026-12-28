//! Relations between narrators: a first narrator and a second one, the type of relation and whether
//! it is a teacher link, and the saying that reports it.

use rusqlite::Connection;

use crate::criticism::{CriticGroup, NarratorSayings};

/// A relation of two narrators.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct Relation {
    pub first_id: i64,
    pub second_id: i64,
    pub say_id: Option<i64>,
    pub type_id: Option<i64>,
    pub is_teacher: Option<bool>,
    pub reserve: Option<String>,
}

fn relation_from(r: &rusqlite::Row<'_>) -> rusqlite::Result<Relation> {
    Ok(Relation {
        first_id: r.get(0)?,
        second_id: r.get(1)?,
        say_id: r.get(2)?,
        type_id: r.get(3)?,
        is_teacher: r.get(4)?,
        reserve: r.get(5)?,
    })
}

/// The relations with the given first narrator, in the order of the second narrator and the saying.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn from_first(conn: &Connection, first_id: i64) -> rusqlite::Result<Vec<Relation>> {
    conn.prepare("SELECT first_id, second_id, say_id, type_id, is_teacher, reserve FROM narrator_relation WHERE first_id = ?1 ORDER BY second_id, say_id")?
        .query_map([first_id], relation_from)?
        .collect()
}

/// A second narrator a classification's saying names (`narrator_relation.second_id`).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct RelatedNarrator {
    /// The saying of the row that names him.
    pub say_id: i64,
    pub narrator_id: i64,
    /// His short name, or the full one.
    pub name: String,
    /// The row's `is_teacher`: he is on the upper side of the relation, the one the narrator narrates from (or would);
    /// on «الاختلاط» rows it says what `reserve` says («قبل الاختلاط»).
    pub is_teacher: bool,
    /// «قبل الاختلاط» or «بعد الاختلاط»: when he heard from the narrator, on the 409 rows of «الاختلاط» that name
    /// someone; none elsewhere.
    pub reserve: Option<String>,
}

/// One classification of a narrator (a relation type, «تصنيفات خاصة وفوائد»): the sayings that establish it, by
/// critic as «أقوال العلماء» shows them, and the second narrators they name.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct Classification {
    pub type_id: i64,
    /// The type's name («الإرسال», «التدليس» …).
    pub name: Option<String>,
    pub groups: Vec<CriticGroup>,
    /// The second narrators of its rows, in the rows' order, each once a saying; none for the rows whose second is 0
    /// («[راو لم نهتد إلى تعيينه]»), the narrator himself (15 rows) or no narrator row (23).
    pub narrators: Vec<RelatedNarrator>,
}

/// A narrator's classifications, in the order of the types (`sibling_ord`): each type he has as
/// the first narrator, with its sayings, each once (by critic, with their references, as
/// [`crate::criticism::sayings_by_critic`]), and the second narrators they name. With `second_id`, only the rows with that
/// second narrator (the relations between two narrators).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn classifications(
    conn: &Connection,
    first_id: i64,
    second_id: Option<i64>,
) -> rusqlite::Result<Vec<Classification>> {
    let mut stmt = conn.prepare(
        "SELECT r.type_id, t.text, r.say_id, r.second_id, r.is_teacher, NULLIF(TRIM(r.reserve), ''),
                COALESCE(NULLIF(n.short_name, ''), n.name)
         FROM narrator_relation r LEFT JOIN narrator_relation_type t ON t.id = r.type_id
         LEFT JOIN narrator n ON n.id = r.second_id AND r.second_id NOT IN (0, r.first_id)
         WHERE r.first_id = ?1 AND (?2 IS NULL OR r.second_id = ?2)
         ORDER BY t.sibling_ord, r.type_id, r.seq",
    )?;
    let mut types: Vec<(Classification, Vec<i64>)> = Vec::new();
    let rows = stmt.query_map(rusqlite::params![first_id, second_id], |r| {
        Ok((
            r.get::<_, Option<i64>>(0)?.unwrap_or(0),
            r.get::<_, Option<String>>(1)?,
            r.get::<_, Option<i64>>(2)?,
            r.get::<_, i64>(3)?,
            r.get::<_, Option<bool>>(4)?.unwrap_or(false),
            r.get::<_, Option<String>>(5)?,
            r.get::<_, Option<String>>(6)?,
        ))
    })?;
    for row in rows {
        let (type_id, type_name, say_id, second, is_teacher, reserve, name) = row?;
        if types.last().is_none_or(|(c, _)| c.type_id != type_id) {
            types.push((
                Classification {
                    type_id,
                    name: type_name,
                    groups: Vec::new(),
                    narrators: Vec::new(),
                },
                Vec::new(),
            ));
        }
        let Some((class, says)) = types.last_mut() else {
            continue;
        };
        let Some(say_id) = say_id else { continue };
        if !says.contains(&say_id) {
            says.push(say_id);
        }
        if let Some(name) = name.filter(|n| !n.trim().is_empty())
            && !class
                .narrators
                .iter()
                .any(|n| n.say_id == say_id && n.narrator_id == second)
        {
            class.narrators.push(RelatedNarrator {
                say_id,
                narrator_id: second,
                name,
                is_teacher,
                reserve,
            });
        }
    }
    if types.is_empty() {
        return Ok(Vec::new());
    }
    let sayings = NarratorSayings::read(conn, first_id)?;
    types
        .into_iter()
        .map(|(mut class, says)| {
            class.groups = sayings.by_critic(conn, |s| says.contains(&s))?;
            Ok(class)
        })
        .collect()
}

/// A relation type by its id and name.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct TypeName {
    pub type_id: i64,
    /// The type's name («الإرسال», «التدليس» …).
    pub name: Option<String>,
}

/// Another narrator a narrator has classifications with, either way.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct RelationPair {
    pub narrator_id: i64,
    /// The types of their rows, each once, in the order of the types' list.
    pub types: Vec<TypeName>,
}

/// The narrators a narrator has classifications with and their types, by narrator id: the rows where he is the first
/// narrator and the other the second, and those where the other is the first and he the second. A row naming
/// nobody (second 0), the narrator himself or no narrator row is no pair, and 0 has none.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn pairs(conn: &Connection, id: i64) -> rusqlite::Result<Vec<RelationPair>> {
    // 0 is the unidentified narrator, the second of 6,100 rows: no one's pair
    if id == 0 {
        return Ok(Vec::new());
    }
    let mut stmt = conn.prepare_cached(
        "SELECT r.other, r.type_id, t.text FROM (
           SELECT second_id AS other, COALESCE(type_id, 0) AS type_id FROM narrator_relation
           WHERE first_id = ?1 AND second_id NOT IN (0, ?1)
           UNION
           SELECT first_id, COALESCE(type_id, 0) FROM narrator_relation WHERE second_id = ?1 AND first_id NOT IN (0, ?1)
         ) r JOIN narrator n ON n.id = r.other LEFT JOIN narrator_relation_type t ON t.id = r.type_id
         ORDER BY r.other, t.sibling_ord, r.type_id",
    )?;
    let rows = stmt.query_map([id], |r| {
        Ok((
            r.get::<_, i64>(0)?,
            TypeName {
                type_id: r.get(1)?,
                name: r.get(2)?,
            },
        ))
    })?;
    let mut out: Vec<RelationPair> = Vec::new();
    for row in rows {
        let (other, kind) = row?;
        match out.last_mut() {
            Some(p) if p.narrator_id == other => p.types.push(kind),
            _ => out.push(RelationPair {
                narrator_id: other,
                types: vec![kind],
            }),
        }
    }
    Ok(out)
}

/// The classifications between two narrators, both ways: those where the narrator is the first and the other the
/// second (from the narrator's sayings), and those where the other is the first (from the other's sayings), each as
/// [`classifications`] gives them.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct PairRelations {
    /// The rows of the narrator (first) with the other (second).
    pub as_first: Vec<Classification>,
    /// The rows of the other (first) with the narrator (second).
    pub as_second: Vec<Classification>,
}

/// The classifications between a narrator and another, both ways ([`PairRelations`]).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn between(conn: &Connection, id: i64, other: i64) -> rusqlite::Result<PairRelations> {
    if id == other || id == 0 || other == 0 {
        return Ok(PairRelations {
            as_first: Vec::new(),
            as_second: Vec::new(),
        });
    }
    Ok(PairRelations {
        as_first: classifications(conn, id, Some(other))?,
        as_second: classifications(conn, other, Some(id))?,
    })
}

/// The narrators that have relations of a type, with how many (`narrator_relation.type_id`), by narrator id.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn narrators_of_type(conn: &Connection, type_id: i64) -> rusqlite::Result<Vec<(i64, i64)>> {
    conn.prepare("SELECT first_id, COUNT(*) FROM narrator_relation WHERE type_id = ?1 GROUP BY first_id ORDER BY first_id")?
        .query_map([type_id], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Narrator 3's relations: «الاختلاط» (2, listed first) and «الإرسال» (3); sayings 1-4 of critic 5.
    fn relations_db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        crate::schema::Schema::load().create(&conn).unwrap();
        conn.create_scalar_function(
            "t",
            1,
            rusqlite::functions::FunctionFlags::SQLITE_UTF8,
            |ctx| ctx.get::<Option<String>>(0),
        )
        .unwrap();
        conn.execute_batch(
            "INSERT INTO narrator (id, name, short_name) VALUES (0, '[راو لم نهتد إلى تعيينه]', '[راو لم نهتد إلى تعيينه]'),
               (3, 'آدم', 'آدم'), (7, 'أنس بن مالك', ''), (8, 'شعبة بن الحجاج', 'شعبة');
             INSERT INTO narrator_relation_type (id, text, parent_id, sibling_ord) VALUES (1, 'التصنيفات الخاصة', 0, 1),
               (2, 'الاختلاط', 1, 1), (3, 'الإرسال', 1, 2);
             INSERT INTO critic (id, scholar_id, scholar_name) VALUES (5, 1, 'أحمد');
             INSERT INTO book (id, title) VALUES (49, 'تهذيب التهذيب');
             INSERT INTO node (id, book_id, part_num, page_num) VALUES (490, 49, 1, 101);
             INSERT INTO critic_say (id, narrator_id, text, sort) VALUES (1, 3, 'أرسل عن أنس', 2),
               (2, 3, 'لم يسمع من أنس', 2), (3, 3, 'سمع منه شعبة قبل أن يختلط', 2), (4, 3, 'لا يعرف له سماع', 2),
               (5, 8, 'سمع من آدم قبل اختلاطه', 2);
             INSERT INTO critic_say_critic (say_id, critic_id, seq) VALUES (1, 5, 1), (2, 5, 2), (3, 5, 3), (4, 5, 4),
               (5, 5, 1);
             INSERT INTO critic_say_source (say_id, service_node_id, link_id, is_hadith_node) VALUES (1, 490, 11, 0),
               (2, 490, 12, 0), (3, 490, 13, 0), (4, 490, 14, 0), (5, 490, 15, 0);
             INSERT INTO narrator_relation (first_id, second_id, say_id, type_id, is_teacher, reserve, seq) VALUES
               (3, 7, 1, 3, 1, '', 1), (3, 7, 2, 3, 1, '', 2), (3, 7, 2, 3, 1, '', 3), (3, 0, 4, 3, 0, '', 4),
               (3, 3, 4, 3, 0, '', 5), (3, 99, 4, 3, 0, '', 6), (3, 8, 3, 2, 1, 'قبل الاختلاط', 7),
               (8, 3, 5, 2, 1, '', 1);",
        )
        .unwrap();
        conn
    }

    #[test]
    fn a_narrators_classifications_come_by_type_with_their_sayings_and_second_narrators() {
        let conn = relations_db();
        let classes = classifications(&conn, 3, None).unwrap();
        let seen: Vec<_> = classes
            .iter()
            .map(|c| {
                (
                    c.type_id,
                    c.name.as_deref().unwrap(),
                    c.groups
                        .iter()
                        .flat_map(|g| g.sayings.iter().map(|s| s.say_ids.clone()))
                        .collect::<Vec<_>>(),
                )
            })
            .collect();
        // the types in their list's order, each saying once, by critic with its reference
        assert_eq!(
            seen,
            [
                (2, "الاختلاط", vec![vec![3]]),
                (3, "الإرسال", vec![vec![1], vec![2], vec![4]]),
            ]
        );
        assert_eq!(classes[1].groups[0].names, ["أحمد"]);
        assert_eq!(
            classes[1].groups[0].sayings[0].refs[0].link_ids,
            [11],
            "the passage to open"
        );
        // Anas once a saying, by his full name when he has no short one; no one for 0, the narrator himself or 99
        let named: Vec<_> = classes[1]
            .narrators
            .iter()
            .map(|n| (n.say_id, n.narrator_id, n.name.as_str(), n.is_teacher))
            .collect();
        assert_eq!(
            named,
            [(1, 7, "أنس بن مالك", true), (2, 7, "أنس بن مالك", true)]
        );
        assert_eq!(
            classes[0].narrators[0].reserve.as_deref(),
            Some("قبل الاختلاط")
        );
        assert_eq!(classes[1].narrators[0].reserve, None);
    }

    #[test]
    fn the_classifications_between_two_narrators_are_those_of_their_rows() {
        let conn = relations_db();
        let classes = classifications(&conn, 3, Some(8)).unwrap();
        assert_eq!(classes.len(), 1);
        assert_eq!(classes[0].type_id, 2);
        assert!(classifications(&conn, 3, Some(42)).unwrap().is_empty());
        assert!(classifications(&conn, 42, None).unwrap().is_empty());
    }

    #[test]
    fn a_narrators_pairs_are_the_others_of_his_rows_either_way_with_their_types() {
        let conn = relations_db();
        let seen = |id| -> Vec<(i64, Vec<i64>)> {
            pairs(&conn, id)
                .unwrap()
                .into_iter()
                .map(|p| (p.narrator_id, p.types.iter().map(|t| t.type_id).collect()))
                .collect()
        };
        // Anas by «الإرسال» once whatever its rows; شعبة by «الاختلاط» (the rows of both ways once); nobody for 0,
        // the narrator himself or 99, who has no narrator row
        assert_eq!(seen(3), [(7, vec![3]), (8, vec![2])]);
        assert_eq!(
            pairs(&conn, 3).unwrap()[0].types[0].name.as_deref(),
            Some("الإرسال")
        );
        // the other side: شعبة's rows with Adam and Adam's with him are one pair; Anas has his from Adam's rows
        assert_eq!(seen(8), [(3, vec![2])]);
        assert_eq!(seen(7), [(3, vec![3])]);
        assert!(seen(42).is_empty());
        assert!(
            seen(0).is_empty(),
            "the unidentified narrator of the row naming nobody"
        );
    }

    #[test]
    fn the_relations_between_two_narrators_are_read_both_ways_from_each_ones_sayings() {
        let conn = relations_db();
        let said = |c: &[Classification]| -> Vec<(i64, Vec<i64>)> {
            c.iter()
                .map(|c| {
                    (
                        c.type_id,
                        c.groups
                            .iter()
                            .flat_map(|g| g.sayings.iter().flat_map(|s| s.say_ids.clone()))
                            .collect(),
                    )
                })
                .collect()
        };
        let both = between(&conn, 3, 8).unwrap();
        assert_eq!(said(&both.as_first), [(2, vec![3])]);
        assert_eq!(said(&both.as_second), [(2, vec![5])]);
        assert_eq!(
            both.as_first[0].narrators[0].reserve.as_deref(),
            Some("قبل الاختلاط")
        );
        // seen from شعبة, the two sides swap
        let other = between(&conn, 8, 3).unwrap();
        assert_eq!(
            (other.as_first, other.as_second),
            (both.as_second, both.as_first)
        );
        let anas = between(&conn, 3, 7).unwrap();
        assert_eq!(said(&anas.as_first), [(3, vec![1, 2])]);
        assert!(anas.as_second.is_empty());
        // nobody, or himself: none
        assert_eq!(between(&conn, 3, 0).unwrap().as_first, []);
        assert_eq!(between(&conn, 3, 3).unwrap().as_first, []);
    }
}
