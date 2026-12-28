//! Criticism of narrators (أقوال أهل العلم في أحوال الرواة): the sayings, their critics and the texts they cite.

use std::collections::HashMap;

use rusqlite::Connection;

/// A scholar who criticised narrators: (id, name, how many sayings of his are recorded).
pub type CriticScholar = (i64, Option<String>, i64);

/// The scholars who said something about narrators, the ones with most sayings first (then by id); a scholar's name
/// is the least of the names of his critic rows that have a saying.
///
/// The answer of `SELECT c.scholar_id, MIN(c.scholar_name), COUNT(DISTINCT sc.say_id) AS n FROM critic c JOIN
/// critic_say_critic sc ON sc.critic_id = c.id GROUP BY c.scholar_id ORDER BY n DESC, c.scholar_id`, which spent
/// 95 ms in SQLite's temporary b-trees for the DISTINCT. Here the 8,935 critic rows and the 171,526 links are read
/// in two plain scans (the join row by row cost more than the links alone) and the (scholar, saying) pairs made
/// distinct by a sort: about 30 ms.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn scholars_with_sayings(conn: &Connection) -> rusqlite::Result<Vec<CriticScholar>> {
    // each critic row: its scholar, its name, and whether a saying links to it
    let mut critics: HashMap<i64, (i64, Option<String>, bool)> = conn
        .prepare("SELECT id, scholar_id, scholar_name FROM critic WHERE scholar_id IS NOT NULL")?
        .query_map([], |r| Ok((r.get(0)?, (r.get(1)?, r.get(2)?, false))))?
        .collect::<Result<_, _>>()?;
    let mut pairs: Vec<(i64, Option<i64>)> = Vec::new();
    let mut links = conn
        .prepare("SELECT critic_id, say_id FROM critic_say_critic WHERE critic_id IS NOT NULL")?;
    let mut rows = links.query([])?;
    while let Some(r) = rows.next()? {
        // a link to a critic missing from the table is left out, as the join did
        if let Some((scholar, _, used)) = critics.get_mut(&r.get(0)?) {
            *used = true;
            pairs.push((*scholar, r.get(1)?));
        }
    }
    pairs.sort_unstable();
    pairs.dedup();
    // MIN leaves out a NULL name
    let mut names: HashMap<i64, &str> = HashMap::new();
    for (scholar, name, used) in critics.values() {
        if let (true, Some(name)) = (*used, name.as_deref()) {
            names
                .entry(*scholar)
                .and_modify(|least| *least = (*least).min(name))
                .or_insert(name);
        }
    }
    let mut out: Vec<CriticScholar> = pairs
        .chunk_by(|a, b| a.0 == b.0)
        .map(|run| {
            let id = run[0].0;
            // COUNT(DISTINCT) leaves out a NULL saying
            let sayings = run.iter().filter(|(_, say)| say.is_some()).count();
            (
                id,
                names.get(&id).map(|n| (*n).to_owned()),
                i64::try_from(sayings).unwrap_or(i64::MAX),
            )
        })
        .collect();
    out.sort_unstable_by(|a, b| b.2.cmp(&a.2).then(a.0.cmp(&b.0)));
    Ok(out)
}

/// A saying about a narrator: (saying id, narrator id, text).
pub type ScholarSaying = (i64, i64, Option<String>);

/// What one scholar said about narrators (each saying once), by narrator.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn sayings_of_scholar(
    conn: &Connection,
    scholar_id: i64,
) -> rusqlite::Result<Vec<ScholarSaying>> {
    conn.prepare(
        "SELECT DISTINCT s.id, s.narrator_id, t(s.text), s.sort FROM critic c
         JOIN critic_say_critic sc ON sc.critic_id = c.id JOIN critic_say s ON s.id = sc.say_id
         WHERE c.scholar_id = ?1 ORDER BY s.narrator_id, s.sort, s.id",
    )?
    .query_map([scholar_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // the counts and names of the SQL the function replaced (COUNT(DISTINCT) in SQLite), on a table where a saying is
    // linked to two critics of one scholar, and to a critic of another
    #[test]
    fn the_scholars_count_each_saying_once_as_count_distinct_did() {
        let conn = Connection::open_in_memory().unwrap();
        crate::schema::Schema::load().create(&conn).unwrap();
        conn.execute_batch(
            "INSERT INTO critic (id, scholar_id, relater_id, scholar_name, relater_name) VALUES
               (1, 10, 0, 'ب', ''), (2, 10, 0, 'ا', ''), (3, 10, 0, '', ''), (4, 20, 0, NULL, ''), (5, 30, 0, 'ج', ''),
               (6, 40, 0, 'د', '');
             INSERT INTO critic_say (id, narrator_id, text, sort) VALUES
               (100, 1, NULL, 1), (101, 1, NULL, 2), (102, 2, NULL, 1), (103, 2, NULL, 2), (104, 3, NULL, 1),
               (105, 3, NULL, 2);
             INSERT INTO critic_say_critic (say_id, critic_id) VALUES
               (100, 1), (100, 2), (101, 1), (100, 4), (102, 4), (103, 5), (104, 5), (105, 5);",
        )
        .unwrap();
        let old: Vec<CriticScholar> = conn
            .prepare(
                "SELECT c.scholar_id, MIN(c.scholar_name), COUNT(DISTINCT sc.say_id) AS n
                 FROM critic c JOIN critic_say_critic sc ON sc.critic_id = c.id
                 GROUP BY c.scholar_id ORDER BY n DESC, c.scholar_id",
            )
            .unwrap()
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        let new = scholars_with_sayings(&conn).unwrap();
        assert_eq!(new, old);
        // the critic row with no saying (3, the empty name) gives no name; scholar 40 has no saying at all
        assert_eq!(
            new,
            [
                (30, Some("ج".to_owned()), 3),
                (10, Some("ا".to_owned()), 2),
                (20, None, 2)
            ]
        );
    }
}
