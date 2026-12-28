//! Packed lists of integers: the unsigned LEB128 varint code shared by the matn comparisons and the markup index.
//!
//! `pack_ids` / `unpack_ids` store a strictly ascending list of ids as a varint count followed by the varint delta of
//! each id from the one before it (the first from 0).

use thiserror::Error;

/// A damaged list.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum PackError {
    #[error("the list ends in the middle of a number")]
    Truncated,
    #[error("a number does not fit in 64 bits")]
    TooLarge,
    #[error("{0} bytes left after the last item")]
    Trailing(usize),
    #[error("the ids are not strictly ascending")]
    NotAscending,
}

pub(crate) fn put(out: &mut Vec<u8>, mut v: u64) {
    while v >= 0x80 {
        out.push((v & 0x7f) as u8 | 0x80);
        v >>= 7;
    }
    out.push(v as u8);
}

pub(crate) fn get(bytes: &[u8], at: &mut usize) -> Result<u64, PackError> {
    let mut v: u64 = 0;
    let mut shift = 0u32;
    loop {
        let b = *bytes.get(*at).ok_or(PackError::Truncated)?;
        *at += 1;
        if shift >= 64 || (shift == 63 && b > 1) {
            return Err(PackError::TooLarge);
        }
        v |= u64::from(b & 0x7f) << shift;
        if b & 0x80 == 0 {
            return Ok(v);
        }
        shift += 7;
    }
}

/// Packs strictly ascending, non-negative ids.
///
/// # Errors
/// [`PackError::NotAscending`] when the ids are negative, repeated or out of order.
pub fn pack_ids(ids: &[i64]) -> Result<Vec<u8>, PackError> {
    let mut out = Vec::with_capacity(ids.len() * 2 + 2);
    put(&mut out, ids.len() as u64);
    let mut prev = -1i64;
    for &id in ids {
        if id <= prev {
            return Err(PackError::NotAscending);
        }
        put(&mut out, (id - prev.max(0)) as u64);
        prev = id;
    }
    Ok(out)
}

/// Unpacks a list made by [`pack_ids`].
///
/// # Errors
/// [`PackError`] for a truncated or oversized list, or bytes after the last id.
pub fn unpack_ids(bytes: &[u8]) -> Result<Vec<i64>, PackError> {
    let mut at = 0;
    let count = get(bytes, &mut at)?;
    let mut out = Vec::with_capacity(usize::try_from(count).unwrap_or(0).min(bytes.len()));
    let mut prev = 0i64;
    for _ in 0..count {
        let delta = i64::try_from(get(bytes, &mut at)?).map_err(|_| PackError::TooLarge)?;
        prev = prev.checked_add(delta).ok_or(PackError::TooLarge)?;
        out.push(prev);
    }
    if at != bytes.len() {
        return Err(PackError::Trailing(bytes.len() - at));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn an_empty_list_round_trips() {
        assert_eq!(
            unpack_ids(&pack_ids(&[]).unwrap()).unwrap(),
            Vec::<i64>::new()
        );
    }

    #[test]
    fn zero_and_large_ids_round_trip() {
        let ids = [0, 1, 127, 128, 16_384, 3_000_000_000, i64::MAX / 2];
        assert_eq!(unpack_ids(&pack_ids(&ids).unwrap()).unwrap(), ids);
    }

    #[test]
    fn ascending_lists_cost_about_a_byte_per_close_id() {
        let ids: Vec<i64> = (1000..1100).collect();
        assert!(pack_ids(&ids).unwrap().len() <= 100 + 3);
    }

    #[test]
    fn unordered_repeated_or_negative_ids_are_refused() {
        assert_eq!(pack_ids(&[2, 1]), Err(PackError::NotAscending));
        assert_eq!(pack_ids(&[1, 1]), Err(PackError::NotAscending));
        assert_eq!(pack_ids(&[-1]), Err(PackError::NotAscending));
    }

    #[test]
    fn damaged_lists_are_reported() {
        assert_eq!(unpack_ids(&[2, 5]), Err(PackError::Truncated));
        let mut ok = pack_ids(&[3, 9]).unwrap();
        ok.push(0);
        assert_eq!(unpack_ids(&ok), Err(PackError::Trailing(1)));
        assert_eq!(
            unpack_ids(&[
                1, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x7f
            ]),
            Err(PackError::TooLarge)
        );
    }

    proptest! {
        #[test]
        fn any_ascending_list_round_trips(set in proptest::collection::btree_set(0i64..(1i64 << 40), 0..300)) {
            let ids: Vec<i64> = set.into_iter().collect();
            prop_assert_eq!(unpack_ids(&pack_ids(&ids).unwrap()).unwrap(), ids);
        }
    }
}
