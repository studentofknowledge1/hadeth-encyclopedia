//! Text codec of `content.db`: UTF-8, each record compressed on its own with zstd,
//! using the dictionary trained for its column, content checksum on.
//!
//! A stored cell is one of: SQL `NULL` (no text), an empty blob (the empty string), or a zstd frame.
//! The codec only sees the last two; `NULL` is the caller's.

use std::fmt;

use thiserror::Error;
use zstd::bulk::{Compressor, Decompressor};
use zstd::zstd_safe::{CParameter, get_frame_content_size};

/// The compression level of the text cells.
pub const LEVEL: i32 = 19;

/// The id of the dictionary a zstd dictionary file carries, `None` for no dictionary.
#[must_use]
pub fn dictionary_id(dict: &[u8]) -> Option<u32> {
    zstd::zstd_safe::get_dict_id_from_dict(dict).map(std::num::NonZeroU32::get)
}

/// The id of the dictionary a stored frame was compressed with, `None` when it used none.
#[must_use]
pub fn frame_dictionary_id(stored: &[u8]) -> Option<u32> {
    zstd::zstd_safe::get_dict_id_from_frame(stored).map(std::num::NonZeroU32::get)
}

/// The largest record the decoder accepts, as a guard against a damaged frame header.
pub const MAX_RECORD_BYTES: u64 = 256 * 1024 * 1024;

/// Errors of the text codec.
#[derive(Debug, Error)]
pub enum CodecError {
    /// The dictionary could not be used.
    #[error("dictionary rejected: {0}")]
    Dictionary(std::io::Error),
    /// Compression failed.
    #[error("compression failed: {0}")]
    Compress(std::io::Error),
    /// The frame is damaged, was made with another dictionary, or fails its checksum.
    #[error("record is damaged or was made with another dictionary: {0}")]
    Decompress(std::io::Error),
    /// The frame does not state its size, or states an absurd one.
    #[error("frame header has no usable content size")]
    BadHeader,
    /// The decompressed bytes are not UTF-8.
    #[error("decompressed record is not UTF-8")]
    NotUtf8,
    /// Dictionary training failed (too few or too small samples).
    #[error("dictionary training failed: {0}")]
    Training(std::io::Error),
}

/// A trained dictionary: the bytes stored in `_dict`, and nothing else.
#[derive(Clone, PartialEq, Eq)]
pub struct Dictionary(Vec<u8>);

impl Dictionary {
    /// Wraps stored dictionary bytes.
    #[must_use]
    pub fn from_bytes(bytes: Vec<u8>) -> Self {
        Self(bytes)
    }

    /// The bytes to store.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    /// Trains a dictionary of at most `max_bytes` on `samples`, one text per record.
    ///
    /// # Errors
    /// [`CodecError::Training`] when the samples are too few or too small for zstd.
    pub fn train<S: AsRef<str>>(samples: &[S], max_bytes: usize) -> Result<Self, CodecError> {
        let raw: Vec<&[u8]> = samples.iter().map(|s| s.as_ref().as_bytes()).collect();
        zstd::dict::from_samples(&raw, max_bytes)
            .map(Self)
            .map_err(CodecError::Training)
    }
}

impl fmt::Debug for Dictionary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Dictionary({} bytes)", self.0.len())
    }
}

/// Decodes the records of one column: what reading content.db needs (no compressor is made).
pub struct TextDecoder {
    dec: Decompressor<'static>,
}

impl fmt::Debug for TextDecoder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TextDecoder")
    }
}

impl TextDecoder {
    /// A decoder for a column with the given dictionary.
    ///
    /// # Errors
    /// [`CodecError::Dictionary`] when zstd rejects the dictionary bytes.
    pub fn new(dict: &Dictionary) -> Result<Self, CodecError> {
        let dec = Decompressor::with_dictionary(dict.as_bytes()).map_err(CodecError::Dictionary)?;
        Ok(Self { dec })
    }

    /// Decompresses one record and checks its checksum.
    ///
    /// # Errors
    /// A [`CodecError`] when the frame is damaged, made with another dictionary, or not UTF-8.
    pub fn decode(&mut self, stored: &[u8]) -> Result<String, CodecError> {
        if stored.is_empty() {
            return Ok(String::new());
        }
        let size = get_frame_content_size(stored)
            .ok()
            .flatten()
            .filter(|n| *n <= MAX_RECORD_BYTES)
            .ok_or(CodecError::BadHeader)?;
        let capacity = usize::try_from(size).map_err(|_| CodecError::BadHeader)?;
        let bytes = self
            .dec
            .decompress(stored, capacity)
            .map_err(CodecError::Decompress)?;
        String::from_utf8(bytes).map_err(|_| CodecError::NotUtf8)
    }
}

/// Encodes and decodes the records of one column (writing content.db: the tools and the tests).
pub struct TextCodec {
    enc: Compressor<'static>,
    dec: TextDecoder,
}

impl fmt::Debug for TextCodec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TextCodec")
    }
}

impl TextCodec {
    /// A codec for a column with the given dictionary.
    ///
    /// # Errors
    /// [`CodecError::Dictionary`] when zstd rejects the dictionary bytes.
    pub fn new(dict: &Dictionary) -> Result<Self, CodecError> {
        let mut enc =
            Compressor::with_dictionary(LEVEL, dict.as_bytes()).map_err(CodecError::Dictionary)?;
        enc.set_parameter(CParameter::ChecksumFlag(true))
            .map_err(CodecError::Dictionary)?;
        Ok(Self {
            enc,
            dec: TextDecoder::new(dict)?,
        })
    }

    /// Compresses one record. The empty string is stored as an empty blob.
    ///
    /// # Errors
    /// [`CodecError::Compress`] if zstd fails.
    pub fn encode(&mut self, text: &str) -> Result<Vec<u8>, CodecError> {
        if text.is_empty() {
            return Ok(Vec::new());
        }
        self.enc
            .compress(text.as_bytes())
            .map_err(CodecError::Compress)
    }

    /// Decompresses one record and checks its checksum ([`TextDecoder::decode`]).
    ///
    /// # Errors
    /// A [`CodecError`] when the frame is damaged, made with another dictionary, or not UTF-8.
    pub fn decode(&mut self, stored: &[u8]) -> Result<String, CodecError> {
        self.dec.decode(stored)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn corpus() -> Vec<String> {
        let words = [
            "حَدَّثَنَا",
            "عَنْ",
            "صَلَّى اللَّهُ عَلَيْهِ وَسَلَّمَ",
            "قَالَ",
            "رَسُولُ اللَّهِ",
            "<MMHit HIDs=\"1\">",
        ];
        (0..400)
            .map(|i| {
                (0..12)
                    .map(|j| words[(i * 7 + j * 3 + i / 5) % words.len()])
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect()
    }

    /// The test corpus's dictionary, trained once: training is deterministic (see `same_input_gives_the_same_bytes`)
    /// and is what made the property tests slow (about 45 ms a case in a debug build, 256 cases each), so each case
    /// still gets a fresh codec but not a fresh training.
    static DICT: std::sync::LazyLock<Dictionary> = std::sync::LazyLock::new(|| {
        Dictionary::train(&corpus(), 4096).expect("training on the test corpus")
    });

    fn codec() -> TextCodec {
        TextCodec::new(&DICT).expect("codec")
    }

    #[test]
    fn empty_string_is_an_empty_blob_and_back() {
        let mut c = codec();
        let stored = c.encode("").unwrap();
        assert!(stored.is_empty());
        assert_eq!(c.decode(&stored).unwrap(), "");
    }

    #[test]
    fn whitespace_nul_and_plane_one_characters_survive() {
        let mut c = codec();
        for s in [
            " ",
            "\t\r\n",
            "a\0b",
            "\0",
            "x\u{1F600}y",
            "\u{10FFFF}",
            "ٰ ٱ ۖ ﴿ ﴾ ﷺ ٠١٢",
            "\u{FEFF}start",
        ] {
            let stored = c.encode(s).unwrap();
            assert_eq!(c.decode(&stored).unwrap(), s, "round trip of {s:?}");
        }
    }

    #[test]
    fn same_input_gives_the_same_bytes() {
        // two trainings, not the shared one: the dictionary too must come out the same
        let text = corpus()[3].clone();
        let fresh = || {
            let dict = Dictionary::train(&corpus(), 4096).unwrap();
            TextCodec::new(&dict).unwrap().encode(&text).unwrap()
        };
        assert_eq!(fresh(), fresh());
    }

    #[test]
    fn a_damaged_record_is_refused_not_misread() {
        let mut c = codec();
        let mut stored = c.encode(&corpus()[10]).unwrap();
        let mid = stored.len() / 2;
        stored[mid] ^= 0x55;
        assert!(c.decode(&stored).is_err());
    }

    #[test]
    fn a_truncated_record_is_refused() {
        let mut c = codec();
        let stored = c.encode(&corpus()[11]).unwrap();
        assert!(c.decode(&stored[..stored.len() - 2]).is_err());
    }

    #[test]
    fn another_dictionary_is_refused() {
        let mut c = codec();
        let stored = c.encode(&corpus()[12]).unwrap();
        let other = Dictionary::train(
            &corpus()
                .into_iter()
                .rev()
                .take(300)
                .map(|s| s.replace('ع', "غ"))
                .collect::<Vec<_>>(),
            4096,
        )
        .unwrap();
        let mut c2 = TextCodec::new(&other).unwrap();
        assert!(c2.decode(&stored).is_err());
    }

    #[test]
    fn garbage_is_refused() {
        let mut c = codec();
        assert!(c.decode(&[1, 2, 3, 4, 5]).is_err());
    }

    #[test]
    fn checksum_is_on() {
        // A frame with the checksum flag has bit 2 of the frame header descriptor set.
        let mut c = codec();
        let stored = c.encode(&corpus()[1]).unwrap();
        assert_eq!(stored[4] & 0b100, 0b100);
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 256, ..ProptestConfig::default() })]

        #[test]
        fn any_string_round_trips(s in any::<String>()) {
            let mut c = codec();
            let stored = c.encode(&s).unwrap();
            prop_assert_eq!(c.decode(&stored).unwrap(), s);
        }

        #[test]
        fn arabic_with_marks_round_trips(s in "[\u{0600}-\u{06FF}\u{FB50}-\u{FDFF}\u{FE70}-\u{FEFF} <>=\"0-9]{0,400}") {
            let mut c = codec();
            let stored = c.encode(&s).unwrap();
            prop_assert_eq!(c.decode(&stored).unwrap(), s);
        }
    }
}
