//! sha256 as lower-case hex: of bytes, and of a file read as a stream (a 1 GB `content.db` is never held in memory);
//! and xxHash3-128 of a file, as a stream: the built data's sums, checked at every start (it detects damage, not
//! tampering: 0.13 s for the 1.1 GB `content.db`, against 2.1 s for sha256).

use std::fmt::Write as _;
use std::fs::File;
use std::io::{self, BufReader, Read};
use std::path::Path;

use sha2::{Digest, Sha256};

/// Bytes as lower-case hex.
#[must_use]
pub fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .fold(String::with_capacity(bytes.len() * 2), |mut s, b| {
            let _ = write!(s, "{b:02x}");
            s
        })
}

/// The sha256 of bytes.
#[must_use]
pub fn sha256(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

/// The sha256 of a file, read in a stream.
///
/// # Errors
/// The file cannot be read.
pub fn sha256_file(path: &Path) -> io::Result<String> {
    let mut h = Sha256::new();
    io::copy(
        &mut BufReader::with_capacity(1 << 20, File::open(path)?),
        &mut h,
    )?;
    Ok(hex(&h.finalize()))
}

/// The xxHash3-128 of a file (seed 0), read in a stream, as 32 lower-case hex digits.
///
/// # Errors
/// The file cannot be read.
pub fn xxh3_file(path: &Path) -> io::Result<String> {
    let mut h = twox_hash::XxHash3_128::new();
    let mut file = File::open(path)?;
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = match file.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        h.write(&buf[..n]);
    }
    Ok(format!("{:032x}", h.finish_128()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_and_its_bytes_have_the_same_sum() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("f");
        std::fs::write(&p, b"abc").unwrap();
        let known = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert_eq!(sha256(b"abc"), known);
        assert_eq!(sha256_file(&p).unwrap(), known);
        assert_eq!(hex(&[0, 255, 16]), "00ff10");
    }

    // the stream gives the one-shot sum, across the buffer's size too; an empty file has the known empty sum
    #[test]
    fn a_file_streamed_has_its_one_shot_xxh3() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("f");
        let bytes: Vec<u8> = (0..(3 << 20) + 17).map(|i: u32| (i % 251) as u8).collect();
        std::fs::write(&p, &bytes).unwrap();
        let want = format!("{:032x}", twox_hash::XxHash3_128::oneshot(&bytes));
        assert_eq!(xxh3_file(&p).unwrap(), want);
        std::fs::write(&p, b"").unwrap();
        assert_eq!(xxh3_file(&p).unwrap(), "99aa06d3014798d86001c324468d497f");
        assert_eq!(
            xxh3_file(&dir.path().join("none")).unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
    }
}
