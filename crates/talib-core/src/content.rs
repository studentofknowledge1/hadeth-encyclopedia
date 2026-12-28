//! `content.db` for reading: opened read-only, checked against its schema version, with the SQL
//! function `t(blob)` that decompresses a text cell.
//!
//! Each compressed cell is a zstd frame that names the dictionary it was made with, so `t(blob)` needs no table or
//! column: it finds the dictionary in `_dict` by the id in the frame.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use rusqlite::functions::FunctionFlags;
use rusqlite::types::ValueRef;
use rusqlite::{Connection, OpenFlags};
use thiserror::Error;

use crate::schema::SCHEMA_VERSION;
use crate::text::{CodecError, Dictionary, TextDecoder, dictionary_id, frame_dictionary_id};

/// Why a `content.db` cannot be used.
#[derive(Debug, Error)]
pub enum ContentError {
    /// The file is missing or cannot be read.
    #[error("cannot read {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    /// SQLite refused the file (not a database, damaged).
    #[error("sqlite: {0}")]
    Sqlite(#[from] rusqlite::Error),
    /// The file was written for another schema version.
    #[error("schema version {found} (this program reads {expected})")]
    SchemaVersion { expected: u32, found: String },
    /// A dictionary of `_dict` was rejected by zstd.
    #[error("dictionary {tbl}.{col}: {source}")]
    Dictionary {
        tbl: String,
        col: String,
        #[source]
        source: CodecError,
    },
}

/// A `content.db` opened for reading.
#[derive(Debug)]
pub struct ContentDb {
    conn: Connection,
}

/// Registers the SQL function `t(blob)` (text of a compressed cell) on a connection to a `content.db`, with the
/// dictionaries of its `_dict` table.
///
/// # Errors
/// A [`ContentError`] when `_dict` cannot be read or holds a dictionary zstd cannot use.
pub fn register_text_function(conn: &Connection) -> Result<(), ContentError> {
    let mut codecs: HashMap<u32, TextDecoder> = HashMap::new();
    {
        let mut stmt = conn.prepare("SELECT tbl, col, bytes FROM _dict")?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Vec<u8>>(2)?,
            ))
        })?;
        for row in rows {
            let (tbl, col, bytes) = row?;
            // columns without a dictionary (too few records to train one) are plain zstd frames, id 0
            let id = dictionary_id(&bytes).unwrap_or(0);
            if codecs.contains_key(&id) {
                continue;
            }
            let codec = TextDecoder::new(&Dictionary::from_bytes(bytes))
                .map_err(|source| ContentError::Dictionary { tbl, col, source })?;
            codecs.insert(id, codec);
        }
    }
    let codecs = Mutex::new(codecs);
    conn.create_scalar_function(
        "t",
        1,
        FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC,
        move |ctx| {
            let blob = match ctx.get_raw(0) {
                ValueRef::Null => return Ok(None),
                ValueRef::Blob(b) => b,
                _ => return Err(rusqlite::Error::UserFunctionError("t: not a blob".into())),
            };
            if blob.is_empty() {
                return Ok(Some(String::new()));
            }
            let id = frame_dictionary_id(blob).unwrap_or(0);
            let mut codecs = codecs
                .lock()
                .map_err(|_| rusqlite::Error::UserFunctionError("t: poisoned".into()))?;
            let codec = codecs.get_mut(&id).ok_or_else(|| {
                rusqlite::Error::UserFunctionError(format!("t: no dictionary {id} in _dict").into())
            })?;
            codec
                .decode(blob)
                .map(Some)
                .map_err(|e| rusqlite::Error::UserFunctionError(Box::new(e)))
        },
    )?;
    Ok(())
}

/// How many prepared statements a content connection keeps.
const STATEMENT_CACHE: usize = 64;

impl ContentDb {
    /// Opens a `content.db` read-only and registers `t(blob)`.
    ///
    /// # Errors
    /// A [`ContentError`] when the file is missing, is not a database, has another schema version, or has a
    /// dictionary zstd cannot use.
    pub fn open(path: &Path) -> Result<Self, ContentError> {
        fs::metadata(path).map_err(|source| ContentError::Io {
            path: path.to_owned(),
            source,
        })?;
        let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        let found: String = conn.query_row(
            "SELECT value FROM _meta WHERE key = 'schema_version'",
            [],
            |r| r.get(0),
        )?;
        if found != SCHEMA_VERSION.to_string() {
            return Err(ContentError::SchemaVersion {
                expected: SCHEMA_VERSION,
                found,
            });
        }
        register_text_function(&conn)?;
        // the reads keep their per-row statements prepared (`prepare_cached`); one text node with its record and a
        // catalog row with its book use about 20, past rusqlite's default of 16
        conn.set_prepared_statement_cache_capacity(STATEMENT_CACHE);
        Ok(Self { conn })
    }

    /// The connection, for queries (use `t(column)` for compressed text).
    #[must_use]
    pub fn connection(&self) -> &Connection {
        &self.conn
    }

    /// The connection, consumed.
    #[must_use]
    pub fn into_connection(self) -> Connection {
        self.conn
    }
}
