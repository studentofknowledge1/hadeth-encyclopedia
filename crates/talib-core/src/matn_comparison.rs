//! The matn comparisons of one master hadith, packed in a list: the pairs
//! `(slave, note, match sort)` in the order of the data, repeated pairs kept.
//!
//! Format: a varint count, then per pair a varint `flags_and_note`, the slave as a zigzag varint delta from the
//! previous slave of the list, and the match sort as a varint. `flags_and_note = ((note + 1) << 2) | (slave is NULL) << 1 |
//! (sort is NULL)`, with `note + 1 = 0` for a NULL note; a NULL slave or sort writes nothing. All integers are 64 bit.

use rusqlite::{Connection, OptionalExtension};

/// One comparison of a master hadith with another.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct Pair {
    /// The compared hadith node (the data holds junk values in one book's, so any integer).
    pub slave: Option<i64>,
    /// Row of `matn_comparison_note`, `None` for NULL.
    pub note: Option<i64>,
    /// Sort key of the match.
    pub sort: Option<i64>,
}

pub use crate::packed::PackError;
use crate::packed::{get, put};

fn zigzag(v: i64) -> u64 {
    ((v << 1) ^ (v >> 63)) as u64
}

fn unzigzag(v: u64) -> i64 {
    ((v >> 1) as i64) ^ -((v & 1) as i64)
}

/// Packs the pairs of one master.
#[must_use]
pub fn pack(pairs: &[Pair]) -> Vec<u8> {
    let mut out = Vec::with_capacity(pairs.len() * 4 + 2);
    put(&mut out, pairs.len() as u64);
    let mut prev = 0i64;
    for p in pairs {
        let note = p.note.map_or(0u64, |n| (n + 1) as u64);
        put(
            &mut out,
            (note << 2) | (u64::from(p.slave.is_none()) << 1) | u64::from(p.sort.is_none()),
        );
        if let Some(s) = p.slave {
            put(&mut out, zigzag(s.wrapping_sub(prev)));
            prev = s;
        }
        if let Some(k) = p.sort {
            put(&mut out, zigzag(k));
        }
    }
    out
}

/// Unpacks the pairs of one master.
///
/// # Errors
/// [`PackError`] for a truncated or oversized list, or bytes after the last pair.
pub fn unpack(bytes: &[u8]) -> Result<Vec<Pair>, PackError> {
    let mut at = 0;
    let count = get(bytes, &mut at)?;
    let mut out = Vec::with_capacity(usize::try_from(count).unwrap_or(0).min(bytes.len()));
    let mut prev = 0i64;
    for _ in 0..count {
        let head = get(bytes, &mut at)?;
        let note = head >> 2;
        let slave = if head & 2 == 0 {
            prev = prev.wrapping_add(unzigzag(get(bytes, &mut at)?));
            Some(prev)
        } else {
            None
        };
        let sort = if head & 1 == 0 {
            Some(unzigzag(get(bytes, &mut at)?))
        } else {
            None
        };
        out.push(Pair {
            slave,
            note: (note != 0).then(|| note as i64 - 1),
            sort,
        });
    }
    if at != bytes.len() {
        return Err(PackError::Trailing(bytes.len() - at));
    }
    Ok(out)
}

/// The comparisons of a master hadith, in the stored order (empty when it has none).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails; a damaged list is reported as a conversion failure.
pub fn pairs(conn: &Connection, master_id: i64) -> rusqlite::Result<Vec<Pair>> {
    let blob: Option<Vec<u8>> = conn
        .query_row(
            "SELECT pairs FROM matn_comparison WHERE master_id = ?1",
            [master_id],
            |r| r.get(0),
        )
        .optional()?;
    match blob {
        None => Ok(Vec::new()),
        Some(b) => unpack(&b).map_err(|e| {
            rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Blob, Box::new(e))
        }),
    }
}

/// A comparison with its note resolved to text.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
#[schema(as = MatnComparison)]
pub struct Comparison {
    pub slave: Option<i64>,
    pub note: Option<String>,
    pub sort: Option<i64>,
}

/// The book of a master hadith: its node's book, or the one recorded for a hadith that has no node.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn book_of_master(conn: &Connection, master_id: i64) -> rusqlite::Result<Option<i64>> {
    if let Some(b) = conn
        .query_row("SELECT book_id FROM node WHERE id = ?1", [master_id], |r| {
            r.get(0)
        })
        .optional()?
    {
        return Ok(Some(b));
    }
    conn.query_row(
        "SELECT book_id FROM missing_hadith WHERE hadith_id = ?1",
        [master_id],
        |r| r.get(0),
    )
    .optional()
}

/// The comparisons of a master hadith with the notes read, in match order.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn comparisons(conn: &Connection, master_id: i64) -> rusqlite::Result<Vec<Comparison>> {
    let mut stmt = conn.prepare("SELECT text FROM matn_comparison_note WHERE id = ?1")?;
    let mut out = Vec::new();
    for p in pairs(conn, master_id)? {
        let note = match p.note {
            None => None,
            Some(id) => stmt.query_row([id], |r| r.get::<_, String>(0)).optional()?,
        };
        out.push(Comparison {
            slave: p.slave,
            note,
            sort: p.sort,
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn p(slave: i64, note: i64, sort: i64) -> Pair {
        Pair {
            slave: Some(slave),
            note: Some(note),
            sort: Some(sort),
        }
    }

    #[test]
    fn an_empty_list_round_trips() {
        assert_eq!(unpack(&pack(&[])).unwrap(), vec![]);
    }

    #[test]
    fn repeated_pairs_and_the_order_are_kept() {
        let list = vec![p(900, 1, 5), p(10, 0, 2), p(10, 0, 2), p(11, 53, 100)];
        assert_eq!(unpack(&pack(&list)).unwrap(), list);
    }

    #[test]
    fn nulls_junk_and_extreme_ids_round_trip() {
        let list = vec![
            Pair {
                slave: None,
                note: None,
                sort: None,
            },
            p(i64::from(i32::MIN), 0, 1),
            p(2_030_632_960, 52, 100),
            Pair {
                slave: Some(-1),
                note: None,
                sort: Some(0),
            },
            Pair {
                slave: Some(i64::MAX),
                note: Some(0),
                sort: None,
            },
            Pair {
                slave: Some(i64::MIN),
                note: Some(1),
                sort: Some(i64::MIN),
            },
        ];
        assert_eq!(unpack(&pack(&list)).unwrap(), list);
    }

    #[test]
    fn a_damaged_list_is_an_error() {
        let bytes = pack(&[p(1, 2, 3), p(4, 5, 6)]);
        assert_eq!(unpack(&bytes[..bytes.len() - 1]), Err(PackError::Truncated));
        let mut more = bytes.clone();
        more.push(0);
        assert_eq!(unpack(&more), Err(PackError::Trailing(1)));
        assert_eq!(unpack(&[0xff; 11]), Err(PackError::TooLarge));
        assert_eq!(unpack(&[]), Err(PackError::Truncated));
    }

    #[test]
    fn close_slaves_pack_small() {
        let list: Vec<Pair> = (0..1000).map(|i| p(500_000 + i * 3, 1, 50)).collect();
        assert!(pack(&list).len() < 4 * list.len());
    }

    fn arb_pair() -> impl Strategy<Value = Pair> {
        (
            proptest::option::of(any::<i64>()),
            proptest::option::of(0..i64::MAX / 8),
            proptest::option::of(any::<i64>()),
        )
            .prop_map(|(slave, note, sort)| Pair { slave, note, sort })
    }

    proptest! {
        #[test]
        fn any_list_round_trips(list in proptest::collection::vec(arb_pair(), 0..40)) {
            prop_assert_eq!(unpack(&pack(&list)).unwrap(), list);
        }
    }
}
