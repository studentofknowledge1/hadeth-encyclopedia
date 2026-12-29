//! The data as shipped, and the first-run build.
//!
//! [`pack`] makes the shipped form of the content: `content.db` without its SQL indexes, compressed with zstd, and each
//! file of the search index compressed on its own, with a `manifest.json` that says what was taken out and the sha256
//! and row counts to check after the build. [`build`] puts it back on the user's machine in named steps, reporting its
//! progress: it decompresses `content.db`, creates its indexes again, runs `ANALYZE`, decompresses the search index
//! and writes its dictionary in the form that opens without decoding (`dict.bin`), and checks every file and table
//! against the manifest.
//!
//! The build is deterministic: the same packed data gives the same bytes on every machine. So `pack` builds it once
//! into a scratch folder and records the xxHash3-128 of every built file in the manifest (`built`: `content.db` after
//! its indexes and `ANALYZE`, and each file of the built index, `dict.bin` too). The first-start build compares what
//! it built with those sums and fails if one differs ([`DataError::Mismatch`]); at every start the app hashes the
//! built files again in the background ([`verify`]), so data damaged since its build (a disk error) is found and
//! built anew. The chain to upstream: `source_sha256` (the upstream `content.db`, data/SOURCE.md) → the packed files'
//! sha256 → the built files' xxHash3-128. The built `content.db` never changes after the build: the app opens it
//! read-only, in SQLite's rollback-journal mode, and writes no `ANALYZE` or `PRAGMA optimize` to it.
//!
//! The build works in `<data>/.building/` and moves its files into `<data>` only at the end; `built.json`, a copy of
//! the manifest, is written last. Data built before is removed first, `built.json` before all: it is of no use to an
//! app that has other packed data, and the disk then holds one content, not two. [`room`] says how much that is and
//! [`check_room`] whether the disk has it; the installer for Windows asks for the same number (`talib-cli room`). The data is ready only when `built.json` is the shipped manifest ([`is_built`]), so
//! an interrupted build never leaves half-built data in use: the next start begins again, and other packed data
//! (another manifest) is built anew.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use rusqlite::{Connection, OpenFlags};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;

/// The manifest of the packed data, next to the packed files.
pub const MANIFEST: &str = "manifest.json";
/// The mark of a finished build in the data folder: a copy of the manifest it was built from.
pub const BUILT: &str = "built.json";
/// The content database, packed as `content.db.zst`.
pub const CONTENT_DB: &str = "content.db";
/// The folder of the search index, in the source, the packed data and the built data.
pub const INDEX_DIR: &str = "index";
/// The folder a build works in, inside the data folder.
const BUILDING: &str = ".building";
/// The file a build holds locked, inside the data folder: a second build (another instance) waits for none, it fails.
const LOCK: &str = ".building.lock";
/// The manifest's format (`built` is optional: a manifest without it is of the same format).
const FORMAT: u32 = 1;
/// The folder `pack` builds its own output in, for the built files' sums, inside the output folder.
const PACK_BUILD: &str = ".pack-build";

/// The archive of the data on the release `data-1` (data/SOURCE.md): what a phone fetches at its first start. Wherever a
/// folder of packed data is named, this file may be named instead ([`is_archive`]): `content.db` with its indexes and the
/// search index, in one tar compressed with zstd. Its manifest is part of the app ([`describe`] wrote it).
pub const ARCHIVE: Archive = Archive {
    url: "https://github.com/studentofknowledge1/hadeth-encyclopedia/releases/download/data-1/talib-data-1.tar.zst",
    name: "talib-data-1.tar.zst",
    bytes: 627_697_378,
    sha256: "3bcc5333369328f6cb93e94e5c9a62e0cca205f024bbec35636291134fa90780",
};
const ARCHIVE_MANIFEST: &str = include_str!("../data/archive-1.json");

/// The data's archive: where it is published, and its name, size and sha256.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Archive {
    pub url: &'static str,
    pub name: &'static str,
    pub bytes: u64,
    pub sha256: &'static str,
}

/// Whether `packed` names the data's archive (a file), there or not yet, and not a folder that [`pack`] wrote.
#[must_use]
pub fn is_archive(packed: &Path) -> bool {
    packed
        .file_name()
        .is_some_and(|n| n.as_encoded_bytes().ends_with(b".tar.zst"))
}

/// Whether the packed data is there.
#[must_use]
pub fn is_there(packed: &Path) -> bool {
    if is_archive(packed) {
        packed.is_file()
    } else {
        packed.join(MANIFEST).is_file()
    }
}

/// Whether the archive is the one published, by its size and its sha256: asked when a build of it failed, which reads
/// every file in it against its own sum.
#[must_use]
pub fn is_whole(archive: &Path) -> bool {
    fs::metadata(archive).is_ok_and(|m| m.len() == ARCHIVE.bytes)
        && sha256_file(archive).is_ok_and(|sum| sum == ARCHIVE.sha256)
}

/// What a build writes beyond the built files, as a part of them (1/20) and at least: measured on the
/// full data (1,455,353,883 bytes), SQLite's temporary files reach 28,853,425 bytes (2%) while an index is made, its
/// journal 17,920, and at no time was there more on the disk than the built files at the end. The rest is for the
/// blocks of the file system and what else the machine writes meanwhile.
const MARGIN_PART: u64 = 20;
const MARGIN_LEAST: u64 = 64 << 20;

/// An error of the pack or the build.
#[derive(Debug, Error)]
pub enum DataError {
    #[error("io: {0}")]
    Io(#[from] io::Error),
    #[error("sqlite: {0}")]
    Sql(#[from] rusqlite::Error),
    #[error("manifest: {0}")]
    Json(#[from] serde_json::Error),
    /// A file or a table that is not what the manifest says.
    #[error("check: {0}")]
    Check(String),
    /// Another build of the same folder is running.
    #[error("the data is already being prepared (another window?)")]
    Busy,
    /// A built file whose xxHash3-128 is not the one `pack` recorded: the build differs, or the disk damaged it.
    #[error("the built data does not match the packed data's record: {0}")]
    Mismatch(String),
    /// The disk has less free space than the build needs (bytes).
    #[error("not enough free space: {needed} bytes are needed, {free} are free")]
    NoRoom { needed: u64, free: u64 },
}

/// The result of this crate.
pub type Result<T> = std::result::Result<T, DataError>;

/// What the packed data holds and what the build must restore.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    pub format: u32,
    pub content: PackedDb,
    /// The files of the search index, by name.
    pub index: Vec<PackedFile>,
    /// The built files and their xxHash3-128, recorded by `pack` from a build of its own; absent in a manifest of an
    /// earlier pack, whose built data is then not checked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub built: Option<Vec<BuiltFile>>,
}

/// A file of the built data: `content.db`, or `index/<name>`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuiltFile {
    /// Its path in the data folder, with `/`.
    pub name: String,
    pub bytes: u64,
    /// xxHash3-128 (seed 0), 32 lower-case hex digits.
    pub xxh3: String,
}

/// What [`verify`] found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// Every built file has the size and sum recorded.
    Matches,
    /// The files that differ (missing, another size or another sum), by name.
    Differs(Vec<String>),
    /// The manifest records no sums (an earlier pack): nothing to compare with.
    Unrecorded,
}

/// The packed `content.db`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackedDb {
    /// sha256 of the source `content.db` (provenance; the built db differs in bytes, not in rows).
    pub source_sha256: String,
    /// Size and sha256 of the db without its indexes, which `content.db.zst` decompresses to.
    pub bytes: u64,
    pub sha256: String,
    /// The `CREATE INDEX` statements taken out, in the order the build runs them.
    pub indexes: Vec<IndexSql>,
    /// Rows of every table, checked after the build.
    pub tables: BTreeMap<String, u64>,
}

/// An index taken out of `content.db`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndexSql {
    pub name: String,
    pub sql: String,
}

/// A file of the search index, packed as `index/<name>.zst`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackedFile {
    pub name: String,
    pub bytes: u64,
    pub sha256: String,
}

/// The build's steps, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[schema(as = SetupStep)]
#[serde(rename_all = "camelCase")]
pub enum Step {
    /// Decompressing `content.db` (progress in bytes).
    Content,
    /// Creating its indexes again (progress in indexes).
    Indexes,
    /// Decompressing the search index and preparing its dictionary (progress in bytes).
    Search,
    /// Checking the tables' rows (progress in tables).
    Check,
}

/// Where the build is: a step and how far into it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Progress {
    pub step: Step,
    pub done: u64,
    pub total: u64,
}

use crate::digest::{hex, sha256_file, xxh3_file};

/// Quotes an SQL identifier (the names come from the db's own schema, never from a user).
fn ident(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

fn table_rows(conn: &Connection) -> Result<BTreeMap<String, u64>> {
    let names: Vec<String> = conn
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name")?
        .query_map([], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    let mut rows = BTreeMap::new();
    for name in names {
        let n: i64 =
            conn.query_row(&format!("SELECT count(*) FROM {}", ident(&name)), [], |r| {
                r.get(0)
            })?;
        rows.insert(name, u64::try_from(n).unwrap_or(0));
    }
    Ok(rows)
}

fn compress(from: &Path, to: &Path, level: i32, workers: u32) -> Result<()> {
    let mut enc = zstd::stream::write::Encoder::new(BufWriter::new(File::create(to)?), level)?;
    enc.multithread(workers)?;
    io::copy(&mut BufReader::new(File::open(from)?), &mut enc)?;
    enc.finish()?.flush()?;
    Ok(())
}

/// The packed files as they decompress, asked for in the manifest's order.
enum Contents<'a> {
    Folder(&'a Path),
    Archive(tar::Entries<'a, Unpacked>),
}

/// The archive as it decompresses.
type Unpacked = zstd::stream::read::Decoder<'static, BufReader<File>>;

fn open_archive(archive: &Path) -> Result<tar::Archive<Unpacked>> {
    Ok(tar::Archive::new(zstd::stream::read::Decoder::new(
        File::open(archive)?,
    )?))
}

/// The folder of the files in the archive.
const ARCHIVED: &str = "data";

impl<'a> Contents<'a> {
    /// The next file, `name` in the data folder (`content.db`, `index/<name>`), as it was before it was packed.
    fn next(&mut self, name: &str) -> Result<Box<dyn Read + 'a>> {
        Ok(match self {
            Contents::Folder(dir) => Box::new(zstd::stream::read::Decoder::new(File::open(
                dir.join(format!("{name}.zst")),
            )?)?),
            Contents::Archive(files) => {
                let file = files
                    .next()
                    .ok_or_else(|| DataError::Check(format!("the archive has no {name}")))??;
                let found = file.path()?.into_owned();
                if found != Path::new(ARCHIVED).join(name) {
                    return Err(DataError::Check(format!(
                        "the archive has {} where {name} should be",
                        found.display()
                    )));
                }
                Box::new(file)
            }
        })
    }
}

/// Writes `from` into `to`, telling `on` the bytes written so far; returns the sha256 of what was written.
fn write_out(mut from: impl Read, to: &Path, mut on: impl FnMut(u64)) -> Result<String> {
    let mut out = BufWriter::new(File::create(to)?);
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    let mut done = 0u64;
    loop {
        let n = from.read(&mut buf)?;
        if n == 0 {
            break;
        }
        out.write_all(&buf[..n])?;
        h.update(&buf[..n]);
        done += n as u64;
        on(done);
    }
    out.flush()?;
    Ok(hex(&h.finalize()))
}

fn index_files(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut files: Vec<PathBuf> = fs::read_dir(dir)?
        .map(|e| e.map(|e| e.path()))
        .collect::<io::Result<Vec<_>>>()?
        .into_iter()
        .filter(|p| p.is_file() && !is_prepared(p))
        .collect();
    files.sort();
    Ok(files)
}

/// `dict.bin` (and its temporary file) is made from `dict.bin.zst` at the first start: never packed.
fn is_prepared(p: &Path) -> bool {
    p.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
        n == crate::search::tantivy_index::DICT_RAW
            || n == format!("{}.tmp", crate::search::tantivy_index::DICT_RAW)
    })
}

fn file_name(p: &Path) -> Result<String> {
    p.file_name()
        .and_then(|n| n.to_str())
        .map(str::to_owned)
        .ok_or_else(|| DataError::Check(format!("not a file name: {}", p.display())))
}

/// Makes the shipped form of `db` (a `content.db`) and `index` (its search index folder) in `out`: `content.db.zst`,
/// `index/<file>.zst` and the manifest. The sources are opened read-only and never changed. `level` and `workers` are
/// zstd's. The packed data is then built once in `out/.pack-build` (removed after), as the first start will build
/// it, and the built files' sums are recorded in the manifest (`built`).
///
/// # Errors
/// Reading the sources or writing `out`.
pub fn pack(db: &Path, index: &Path, out: &Path, level: i32, workers: u32) -> Result<Manifest> {
    // the index folder is made anew: files of an earlier pack would ship in the package
    if out.join(INDEX_DIR).exists() {
        fs::remove_dir_all(out.join(INDEX_DIR))?;
    }
    let scratch = out.join(PACK_BUILD);
    if scratch.exists() {
        fs::remove_dir_all(&scratch)?;
    }
    fs::create_dir_all(out.join(INDEX_DIR))?;
    let tmp = out.join(".pack-content.db");
    if tmp.exists() {
        fs::remove_file(&tmp)?;
    }
    let source_sha256 = sha256_file(db)?;
    // a URI, so the path's own `%`, `?` and `#` are escaped
    let path = db
        .to_string_lossy()
        .replace('%', "%25")
        .replace('?', "%3f")
        .replace('#', "%23");
    let ro = Connection::open_with_flags(
        format!("file:{path}?mode=ro&immutable=1"),
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_URI,
    )?;
    let tables = table_rows(&ro)?;
    let indexes: Vec<IndexSql> = ro
        .prepare("SELECT name, sql FROM sqlite_master WHERE type = 'index' AND sql IS NOT NULL ORDER BY name")?
        .query_map([], |r| Ok(IndexSql { name: r.get(0)?, sql: r.get(1)? }))?
        .collect::<rusqlite::Result<_>>()?;
    ro.execute("VACUUM INTO ?1", [tmp.to_string_lossy()])?;
    drop(ro);
    {
        let rw = Connection::open(&tmp)?;
        for ix in &indexes {
            rw.execute_batch(&format!("DROP INDEX {}", ident(&ix.name)))?;
        }
        rw.execute_batch("VACUUM")?;
    }
    let bytes = fs::metadata(&tmp)?.len();
    let sha256 = sha256_file(&tmp)?;
    compress(&tmp, &out.join(format!("{CONTENT_DB}.zst")), level, workers)?;
    fs::remove_file(&tmp)?;

    let mut files = Vec::new();
    for path in index_files(index)? {
        let name = file_name(&path)?;
        compress(
            &path,
            &out.join(INDEX_DIR).join(format!("{name}.zst")),
            level,
            workers,
        )?;
        files.push(PackedFile {
            bytes: fs::metadata(&path)?.len(),
            sha256: sha256_file(&path)?,
            name,
        });
    }
    let mut manifest = Manifest {
        format: FORMAT,
        content: PackedDb {
            source_sha256,
            bytes,
            sha256,
            indexes,
            tables,
        },
        index: files,
        built: None,
    };
    fs::write(out.join(MANIFEST), serde_json::to_vec_pretty(&manifest)?)?;
    // the build the first start will run, here once, for the sums of what it makes (the folder goes when this
    // returns, also on an error: it must never ship in the package)
    {
        let _cleanup = Work(scratch.clone());
        build(out, &scratch, |_| {})?;
        manifest.built = Some(built_files(&scratch)?);
    }
    fs::write(out.join(MANIFEST), serde_json::to_vec_pretty(&manifest)?)?;
    Ok(manifest)
}

/// The manifest of the data's archive, for [`ARCHIVE`]: what is in it, and the sums of what the first start makes of it,
/// which is made here once, in the new folder `scratch`.
///
/// # Errors
/// An archive that is not one of the data's, or `scratch` not written.
pub fn describe(archive: &Path, scratch: &Path) -> Result<Manifest> {
    let mut files = Vec::new();
    for entry in open_archive(archive)?.entries()? {
        let mut entry = entry?;
        let name = entry
            .path()?
            .strip_prefix(ARCHIVED)
            .ok()
            .and_then(|p| p.to_str().map(str::to_owned))
            .ok_or_else(|| DataError::Check("a file outside data/ in the archive".into()))?;
        let mut h = Sha256::new();
        let bytes = io::copy(&mut entry, &mut h)?;
        files.push(PackedFile {
            name,
            bytes,
            sha256: hex(&h.finalize()),
        });
    }
    let mut files = files.into_iter();
    let db = files
        .next()
        .filter(|f| f.name == CONTENT_DB)
        .ok_or_else(|| DataError::Check(format!("{CONTENT_DB} is not first in the archive")))?;
    let mut manifest = Manifest {
        format: FORMAT,
        content: PackedDb {
            source_sha256: db.sha256.clone(),
            bytes: db.bytes,
            sha256: db.sha256,
            // they are in it
            indexes: Vec::new(),
            tables: BTreeMap::new(),
        },
        index: files
            .map(|f| match f.name.strip_prefix("index/") {
                Some(name) => Ok(PackedFile {
                    name: name.to_owned(),
                    ..f
                }),
                None => Err(DataError::Check(format!("{} in the archive", f.name))),
            })
            .collect::<Result<_>>()?,
        built: None,
    };
    fs::create_dir(scratch)?;
    let _cleanup = Work(scratch.to_owned());
    let db = scratch.join("tables.db");
    let mut tar = open_archive(archive)?;
    write_out(
        Contents::Archive(tar.entries()?).next(CONTENT_DB)?,
        &db,
        |_| {},
    )?;
    manifest.content.tables = table_rows(&Connection::open(&db)?)?;
    fs::remove_file(&db)?;
    build_as(
        &manifest,
        &serde_json::to_vec(&manifest)?,
        archive,
        scratch,
        |_| {},
    )?;
    manifest.built = Some(built_files(scratch)?);
    Ok(manifest)
}

/// The files of the built data in `data` and their sums: `content.db`, then every file of `index/` by name.
fn built_files(data: &Path) -> Result<Vec<BuiltFile>> {
    let mut paths = vec![(CONTENT_DB.to_owned(), data.join(CONTENT_DB))];
    let mut index: Vec<PathBuf> = fs::read_dir(data.join(INDEX_DIR))?
        .map(|e| e.map(|e| e.path()))
        .collect::<io::Result<Vec<_>>>()?
        .into_iter()
        .filter(|p| p.is_file())
        .collect();
    index.sort();
    for p in index {
        paths.push((format!("{INDEX_DIR}/{}", file_name(&p)?), p));
    }
    paths
        .into_iter()
        .map(|(name, p)| {
            Ok(BuiltFile {
                bytes: fs::metadata(&p)?.len(),
                xxh3: xxh3_file(&p)?,
                name,
            })
        })
        .collect()
}

/// The names of the files of `built` that differ in `data` (missing, another size, another sum), in order.
fn differing(data: &Path, built: &[BuiltFile]) -> Vec<String> {
    built
        .iter()
        .filter(|f| {
            let p = data.join(&f.name);
            let same = fs::metadata(&p).is_ok_and(|m| m.len() == f.bytes)
                && xxh3_file(&p).is_ok_and(|h| h == f.xxh3);
            !same
        })
        .map(|f| f.name.clone())
        .collect()
}

/// Checks the built data in `data` against the sums its `built.json` records: each file is read whole and hashed
/// (1.4 GB for the full data: well under a second when the files are in the page cache, as long as reading them from
/// a cold disk). Run it on
/// a thread of its own: nothing waits for it.
///
/// # Errors
/// `built.json` cannot be read.
pub fn verify(data: &Path) -> Result<Verdict> {
    let manifest: Manifest = serde_json::from_slice(&fs::read(data.join(BUILT))?)?;
    Ok(match manifest.built {
        None => Verdict::Unrecorded,
        Some(built) => {
            let names = differing(data, &built);
            if names.is_empty() {
                Verdict::Matches
            } else {
                Verdict::Differs(names)
            }
        }
    })
}

/// The manifest of the packed data in `packed`, as it is written.
fn manifest_text(packed: &Path) -> io::Result<Cow<'static, [u8]>> {
    if is_archive(packed) {
        Ok(Cow::Borrowed(ARCHIVE_MANIFEST.as_bytes()))
    } else {
        fs::read(packed.join(MANIFEST)).map(Cow::Owned)
    }
}

/// Reads the manifest of the packed data in `packed`.
///
/// # Errors
/// A missing or unreadable manifest, or one of another format.
pub fn read_manifest(packed: &Path) -> Result<Manifest> {
    parse_manifest(&manifest_text(packed)?)
}

fn parse_manifest(text: &[u8]) -> Result<Manifest> {
    let m: Manifest = serde_json::from_slice(text)?;
    if m.format != FORMAT {
        return Err(DataError::Check(format!(
            "manifest format {} (this app reads {FORMAT})",
            m.format
        )));
    }
    Ok(m)
}

/// Whether `data` holds a finished build of the packed data in `packed`: its `built.json` is that manifest, and the
/// built files are still there (`content.db`, and each index file at its size), so data deleted or cut short since
/// is built again; the search dictionary `dict.bin` must be this index's, of this layout. Cheap: two small files
/// read, a `stat` per file, the index's metadata and the header of `dict.bin`.
#[must_use]
pub fn is_built(packed: &Path, data: &Path) -> bool {
    let (Ok(m), Ok(b)) = (manifest_text(packed), fs::read(data.join(BUILT))) else {
        return false;
    };
    if *m != b {
        return false;
    }
    let Ok(manifest) = serde_json::from_slice::<Manifest>(&m) else {
        return false;
    };
    let size = |p: PathBuf| fs::metadata(p).ok().map(|m| m.len());
    let index = data.join(INDEX_DIR);
    let dictionary = manifest
        .index
        .iter()
        .any(|f| f.name == crate::search::tantivy_index::DICT);
    size(data.join(CONTENT_DB)).is_some_and(|n| n > 0)
        && manifest
            .index
            .iter()
            .all(|f| size(index.join(&f.name)) == Some(f.bytes))
        // a dict.bin of an earlier layout or another index would be passed over at every start (3.5 s): built again
        && (!dictionary || crate::search::tantivy_index::TantivyIndex::is_prepared(&index))
}

/// Marks the data in `data` as not built (its `built.json` removed), so the next start builds it again: for data
/// that is there but cannot be opened.
///
/// # Errors
/// The mark cannot be removed.
pub fn unbuild(data: &Path) -> Result<()> {
    match fs::remove_file(data.join(BUILT)) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e.into()),
        _ => Ok(()),
    }
}

/// The bytes a build of the manifest's data needs on the disk where nothing is built yet: the built files and a
/// margin. `None` for a manifest of an earlier pack, which records no built files.
#[must_use]
pub fn room(manifest: &Manifest) -> Option<u64> {
    let built: u64 = manifest.built.as_ref()?.iter().map(|f| f.bytes).sum();
    Some(built + (built / MARGIN_PART).max(MARGIN_LEAST))
}

/// The bytes of the files in a folder and its folders, or of a file; 0 when it is not there.
fn size_of(path: &Path) -> u64 {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return 0;
    };
    if !meta.is_dir() {
        return meta.len();
    }
    fs::read_dir(path).map_or(0, |entries| {
        entries.flatten().map(|e| size_of(&e.path())).sum()
    })
}

/// The free bytes of the disk a folder is on, or will be on: of the nearest folder above it that is there.
pub fn free_space(folder: &Path) -> Option<u64> {
    folder
        .ancestors()
        .find(|p| p.is_dir())
        .and_then(|p| fs4::available_space(p).ok())
}

/// Whether the disk has the room to build the packed data in `packed` into `data`: what [`room`] says, less what the
/// build removes first (data built before, a build left half done). `free` stands in for the disk's own number, for
/// the tests. A disk or a manifest that does not say is not held against the build.
///
/// # Errors
/// [`DataError::NoRoom`], with the free space needed and what there is; an unreadable manifest.
pub fn check_room(packed: &Path, data: &Path, free: Option<u64>) -> Result<()> {
    let Some(room) = room(&read_manifest(packed)?) else {
        return Ok(());
    };
    let removed: u64 = [CONTENT_DB, INDEX_DIR, BUILDING]
        .iter()
        .map(|name| size_of(&data.join(name)))
        .sum();
    let needed = room.saturating_sub(removed);
    match free.or_else(|| free_space(data)) {
        Some(free) if free < needed => Err(DataError::NoRoom { needed, free }),
        _ => Ok(()),
    }
}

/// How long [`remove_built`] waits for a file still open: a call that was running as the data was found damaged, the
/// index being opened.
const OPEN_FILES_WAIT: Duration = Duration::from_secs(10);

/// Removes the data built before (`content.db` and `index/`), and no other file of the folder. Windows removes no file
/// that is open: what is still open after a while stays, and is replaced at the end of the build as it is moved in.
fn remove_built(data: &Path) {
    let end = Instant::now() + OPEN_FILES_WAIT;
    for name in [CONTENT_DB, INDEX_DIR] {
        while let Err(e) = remove(&data.join(name)) {
            if Instant::now() >= end {
                eprintln!("{name} of the data built before stays until the end of the build: {e}");
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

/// Removes a file, or a folder and what is in it; nothing when it is not there.
fn remove(path: &Path) -> io::Result<()> {
    if path.is_dir() {
        fs::remove_dir_all(path)
    } else if path.exists() {
        fs::remove_file(path)
    } else {
        Ok(())
    }
}

/// Writes a file's data to the disk. Windows flushes a file only through a handle that may write (`FlushFileBuffers`
/// wants write access: through a read-only handle it fails «Access is denied», which stopped every build there); on
/// Unix a read-only handle does, and the sealed `dict.bin` (0o444, `talib_mapped::seal`) cannot be opened to write.
fn sync_file(path: &Path) -> Result<()> {
    let mut open = fs::OpenOptions::new();
    open.read(true);
    #[cfg(windows)]
    open.write(true);
    open.open(path)?.sync_all()?;
    Ok(())
}

/// Writes a folder's entries (the renames into it) to the disk; there is no such call on Windows.
fn sync_dir(path: &Path) -> Result<()> {
    #[cfg(unix)]
    File::open(path)?.sync_all()?;
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}

/// The work folder of a build, removed with what it holds when the build stops before the end (a full disk keeps
/// no gigabyte of half-built data).
struct Work(PathBuf);

impl Drop for Work {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn replace(from: &Path, to: &Path) -> Result<()> {
    remove(to)?;
    fs::rename(from, to)?;
    Ok(())
}

/// Builds the packed data in `packed` into `data`: `data/content.db` and `data/index/`, then `data/built.json`.
/// `on` is told each advance. Data built there before is removed first; other files of `data` (the user's `user.db`)
/// are never touched.
///
/// # Errors
/// Reading the packed data, writing `data`, or a file or table that differs from the manifest; `data` then holds no
/// `built.json` of this manifest, and the next build starts again.
pub fn build(packed: &Path, data: &Path, on: impl FnMut(Progress)) -> Result<()> {
    let text = manifest_text(packed)?;
    build_as(&parse_manifest(&text)?, &text, packed, data, on)
}

/// [`build`], of the packed data that `manifest` describes; `text` is what `built.json` keeps of it.
fn build_as(
    manifest: &Manifest,
    text: &[u8],
    packed: &Path,
    data: &Path,
    mut on: impl FnMut(Progress),
) -> Result<()> {
    fs::create_dir_all(data)?;
    // one build at a time in a folder: the lock is held until the end (it goes with the file when this returns)
    let lock = File::create(data.join(LOCK))?;
    match lock.try_lock() {
        Ok(()) => {}
        Err(fs::TryLockError::WouldBlock) => return Err(DataError::Busy),
        Err(fs::TryLockError::Error(e)) => return Err(e.into()),
    }
    let work = data.join(BUILDING);
    if work.exists() {
        fs::remove_dir_all(&work)?;
    }
    let _cleanup = Work(work.clone());
    fs::create_dir_all(work.join(INDEX_DIR))?;
    // the data there before must first be said to be built no longer, and only then goes: stopped at any point, the
    // next start finds nothing built and begins again
    unbuild(data)?;
    sync_dir(data)?;
    remove_built(data);

    let c = &manifest.content;
    let db = work.join(CONTENT_DB);
    let total = c.bytes;
    on(Progress {
        step: Step::Content,
        done: 0,
        total,
    });
    let mut tar;
    let mut packed_files = if is_archive(packed) {
        tar = open_archive(packed)?;
        Contents::Archive(tar.entries()?)
    } else {
        Contents::Folder(packed)
    };
    let sha = write_out(packed_files.next(CONTENT_DB)?, &db, |done| {
        on(Progress {
            step: Step::Content,
            done,
            total,
        });
    })?;
    if sha != c.sha256 {
        return Err(DataError::Check(format!(
            "{CONTENT_DB}: sha256 {sha}, the manifest says {}",
            c.sha256
        )));
    }

    let conn = Connection::open(&db)?;
    // SQLite's defaults: measured, a larger cache, temp_store = MEMORY and no journal made the indexes slower (14.5 s
    // against 9.9 s on the full data)
    let total = c.indexes.len() as u64 + 1;
    on(Progress {
        step: Step::Indexes,
        done: 0,
        total,
    });
    for (i, ix) in c.indexes.iter().enumerate() {
        conn.execute_batch(&ix.sql)?;
        on(Progress {
            step: Step::Indexes,
            done: i as u64 + 1,
            total,
        });
    }
    conn.execute_batch("ANALYZE")?;
    on(Progress {
        step: Step::Indexes,
        done: total,
        total,
    });

    let total: u64 = manifest.index.iter().map(|f| f.bytes).sum();
    let mut before = 0u64;
    on(Progress {
        step: Step::Search,
        done: 0,
        total,
    });
    for f in &manifest.index {
        let from = packed_files.next(&format!("{INDEX_DIR}/{}", f.name))?;
        let sha = write_out(from, &work.join(INDEX_DIR).join(&f.name), |done| {
            on(Progress {
                step: Step::Search,
                done: before + done,
                total,
            });
        })?;
        if sha != f.sha256 {
            return Err(DataError::Check(format!(
                "index/{}: sha256 {sha}, the manifest says {}",
                f.name, f.sha256
            )));
        }
        before += f.bytes;
    }
    if manifest
        .index
        .iter()
        .any(|f| f.name == crate::search::tantivy_index::DICT)
    {
        crate::search::tantivy_index::TantivyIndex::prepare(&work.join(INDEX_DIR))
            .map_err(|e| DataError::Check(format!("index: {e}")))?;
    }

    let total = c.tables.len() as u64;
    on(Progress {
        step: Step::Check,
        done: 0,
        total,
    });
    let rows = table_rows(&conn)?;
    drop(conn);
    for (i, (table, want)) in c.tables.iter().enumerate() {
        let got = rows.get(table).copied();
        if got != Some(*want) {
            return Err(DataError::Check(format!(
                "table {table}: {got:?} rows, the manifest says {want}"
            )));
        }
        on(Progress {
            step: Step::Check,
            done: i as u64 + 1,
            total,
        });
    }
    if rows.len() != c.tables.len() {
        return Err(DataError::Check(format!(
            "{} tables, the manifest says {}",
            rows.len(),
            c.tables.len()
        )));
    }
    // what was built, byte for byte, against what `pack` built (a manifest of an earlier pack records nothing)
    if let Some(built) = &manifest.built {
        let names = differing(&work, built);
        if !names.is_empty() {
            return Err(DataError::Mismatch(names.join(", ")));
        }
    }

    // the files on the disk before they are moved, the moves before `built.json`, `built.json` whole or not at all:
    // a power cut at any point leaves either the old state or data that is ready
    sync_file(&db)?;
    for f in fs::read_dir(work.join(INDEX_DIR))? {
        sync_file(&f?.path())?;
    }
    sync_dir(&work.join(INDEX_DIR))?;
    replace(&db, &data.join(CONTENT_DB))?;
    replace(&work.join(INDEX_DIR), &data.join(INDEX_DIR))?;
    sync_dir(data)?;
    let tmp = data.join(format!("{BUILT}.tmp"));
    fs::write(&tmp, text)?;
    sync_file(&tmp)?;
    fs::rename(&tmp, data.join(BUILT))?;
    sync_dir(data)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A small content.db with two tables and an index, and an index folder of two files.
    fn source(dir: &Path) -> (PathBuf, PathBuf) {
        let db = dir.join("src.db");
        let c = Connection::open(&db).unwrap();
        c.execute_batch(
            "CREATE TABLE node (id INTEGER PRIMARY KEY, title TEXT, parent INTEGER);
             CREATE INDEX node_parent ON node (parent);
             CREATE TABLE pair (a INTEGER, b INTEGER, UNIQUE (a, b));
             WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 500)
             INSERT INTO node SELECT i, 'عنوان ' || i, i / 10 FROM n;
             INSERT INTO pair VALUES (1, 2), (2, 3);",
        )
        .unwrap();
        drop(c);
        let index = dir.join("srcindex");
        fs::create_dir_all(&index).unwrap();
        fs::write(index.join("meta.json"), b"{\"segments\":[]}").unwrap();
        fs::write(index.join(".tantivy-meta.lock"), b"").unwrap();
        // a second file with bytes, after meta.json: the search step's progress counts both
        fs::write(index.join("z.store"), [7_u8; 100]).unwrap();
        (db, index)
    }

    fn rows_of(db: &Path) -> Vec<(i64, String, i64)> {
        let c = Connection::open(db).unwrap();
        let mut s = c
            .prepare("SELECT id, title, parent FROM node ORDER BY id")
            .unwrap();
        s.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .unwrap()
            .map(std::result::Result::unwrap)
            .collect()
    }

    #[test]
    fn a_build_restores_the_rows_the_indexes_and_the_index_files() {
        let dir = tempfile::tempdir().unwrap();
        let (db, index) = source(dir.path());
        let packed = dir.path().join("packed");
        let m = pack(&db, &index, &packed, 3, 0).unwrap();
        assert_eq!(
            m.content.indexes.len(),
            1,
            "only the explicit index is taken out"
        );
        assert_eq!(m.content.tables["node"], 500);
        // the source is not changed
        assert_eq!(m.content.source_sha256, sha256_file(&db).unwrap());

        let data = dir.path().join("data");
        assert!(!is_built(&packed, &data));
        let mut steps = Vec::new();
        build(&packed, &data, |p| steps.push(p)).unwrap();
        assert!(is_built(&packed, &data));
        assert_eq!(rows_of(&data.join(CONTENT_DB)), rows_of(&db));
        let c = Connection::open(data.join(CONTENT_DB)).unwrap();
        let ix: i64 = c
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE name = 'node_parent'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(ix, 1);
        assert_eq!(
            fs::read(data.join(INDEX_DIR).join("meta.json")).unwrap(),
            b"{\"segments\":[]}"
        );
        assert!(data.join(INDEX_DIR).join(".tantivy-meta.lock").is_file());
        assert!(!data.join(BUILDING).exists());
        // the steps come in order and each ends complete
        let order: Vec<Step> = steps.iter().map(|p| p.step).fold(Vec::new(), |mut v, s| {
            if v.last() != Some(&s) {
                v.push(s);
            }
            v
        });
        assert_eq!(
            order,
            [Step::Content, Step::Indexes, Step::Search, Step::Check]
        );
        assert!(steps.iter().all(|p| p.done <= p.total));
        for step in &order {
            let done: Vec<u64> = steps
                .iter()
                .filter(|p| p.step == *step)
                .map(|p| p.done)
                .collect();
            assert!(done.windows(2).all(|w| w[0] <= w[1]), "{step:?}: {done:?}");
            let last = steps.iter().rfind(|p| p.step == *step).unwrap();
            assert_eq!(last.done, last.total, "{last:?}");
        }
        // the indexes one by one (one here), then ANALYZE
        let indexes: Vec<u64> = steps
            .iter()
            .filter(|p| p.step == Step::Indexes)
            .map(|p| p.done)
            .collect();
        assert_eq!(indexes, [0, 1, 2]);
    }

    #[test]
    fn a_damaged_pack_is_refused_and_leaves_no_built_mark() {
        let dir = tempfile::tempdir().unwrap();
        let (db, index) = source(dir.path());
        let packed = dir.path().join("packed");
        pack(&db, &index, &packed, 3, 0).unwrap();
        let data = dir.path().join("data");
        build(&packed, &data, |_| {}).unwrap();
        // another index file with the same name: the build of the old manifest must refuse it
        compress_bytes(
            b"{\"segments\":[1]}",
            &packed.join(INDEX_DIR).join("meta.json.zst"),
        );
        let e = build(&packed, &data, |_| {}).unwrap_err();
        assert!(matches!(e, DataError::Check(_)), "{e}");
        assert!(!is_built(&packed, &data));
        // the failed build's work folder is gone
        assert!(!data.join(BUILDING).exists());
    }

    fn built(dir: &Path) -> (PathBuf, PathBuf) {
        let (db, index) = source(dir);
        let packed = dir.join("packed");
        pack(&db, &index, &packed, 3, 0).unwrap();
        let data = dir.join("data");
        build(&packed, &data, |_| {}).unwrap();
        (packed, data)
    }

    #[test]
    fn leftovers_of_an_interrupted_build_are_cleared() {
        let dir = tempfile::tempdir().unwrap();
        let (packed, data) = built(dir.path());
        // a work folder with junk, and an index folder with a file the manifest does not name
        fs::create_dir_all(data.join(BUILDING).join(INDEX_DIR)).unwrap();
        fs::write(data.join(BUILDING).join("content.db"), b"half").unwrap();
        fs::write(data.join(INDEX_DIR).join("stale.idx"), b"old").unwrap();
        build(&packed, &data, |_| {}).unwrap();
        assert!(!data.join(BUILDING).exists());
        assert!(!data.join(INDEX_DIR).join("stale.idx").exists());
        assert!(is_built(&packed, &data));
    }

    /// Another pack than [`source`]'s: its content has one row less.
    fn other_pack(dir: &Path) -> PathBuf {
        let from = dir.join("other");
        fs::create_dir_all(&from).unwrap();
        let (db, index) = source(&from);
        let c = Connection::open(&db).unwrap();
        c.execute_batch("DELETE FROM node WHERE id = 500").unwrap();
        drop(c);
        let packed = dir.join("packed-other");
        pack(&db, &index, &packed, 3, 0).unwrap();
        packed
    }

    #[test]
    fn other_data_is_built_with_the_old_removed_first_and_the_persons_files_kept() {
        let dir = tempfile::tempdir().unwrap();
        let (packed, data) = built(dir.path());
        let other = other_pack(dir.path());
        fs::write(data.join("user.db"), b"mine").unwrap();
        assert!(is_built(&packed, &data) && !is_built(&other, &data));
        let mut seen = 0;
        build(&other, &data, |_| {
            seen += 1;
            // from the first word of the build on, the disk holds one content
            assert!(!data.join(BUILT).exists());
            assert!(!data.join(CONTENT_DB).exists() && !data.join(INDEX_DIR).exists());
            assert!(data.join("user.db").exists());
        })
        .unwrap();
        assert!(seen > 0);
        assert!(is_built(&other, &data));
        assert_eq!(rows_of(&data.join(CONTENT_DB)).len(), 499);
        assert_eq!(fs::read(data.join("user.db")).unwrap(), b"mine");
    }

    #[test]
    fn a_rebuild_that_was_stopped_begins_again() {
        let dir = tempfile::tempdir().unwrap();
        let (_, data) = built(dir.path());
        let other = other_pack(dir.path());
        // killed in the middle: a panic out of the build, then what it had written, put back
        let stopped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            build(&other, &data, |p| {
                assert!(p.step != Step::Search, "stopped here");
            })
        }));
        assert!(stopped.is_err());
        fs::create_dir_all(data.join(BUILDING)).unwrap();
        fs::write(data.join(BUILDING).join(CONTENT_DB), b"half").unwrap();
        assert!(!is_built(&other, &data));
        build(&other, &data, |_| {}).unwrap();
        assert!(is_built(&other, &data));
        assert_eq!(verify(&data).unwrap(), Verdict::Matches);
    }

    #[test]
    fn the_room_is_the_built_files_and_a_margin_less_what_the_build_removes() {
        let dir = tempfile::tempdir().unwrap();
        let (db, index) = source(dir.path());
        let packed = dir.path().join("packed");
        let mut m = pack(&db, &index, &packed, 3, 0).unwrap();
        let files: u64 = m.built.as_ref().unwrap().iter().map(|f| f.bytes).sum();
        let whole = files + MARGIN_LEAST;
        assert_eq!(room(&m), Some(whole));
        let data = dir.path().join("not/yet/there");
        let needs = |free: u64| match check_room(&packed, &data, Some(free)) {
            Ok(()) => None,
            Err(DataError::NoRoom { needed, free: f }) => Some((needed, f)),
            Err(e) => panic!("{e}"),
        };
        assert_eq!(needs(whole), None);
        assert_eq!(needs(whole - 1), Some((whole, whole - 1)));
        // the disk's own number, of a folder that is not there yet
        assert!(free_space(&data).unwrap() > 0);
        // data built before and a build left half done go first: their room is there; the person's files stay
        build(&packed, &data, |_| {}).unwrap();
        fs::write(data.join("user.db"), [0_u8; 5000]).unwrap();
        assert_eq!(needs(whole - files), None);
        assert_eq!(needs(0), Some((whole - files, 0)));
        fs::create_dir_all(data.join(BUILDING)).unwrap();
        fs::write(data.join(BUILDING).join(CONTENT_DB), [0_u8; 1000]).unwrap();
        assert_eq!(needs(0), Some((whole - files - 1000, 0)));
        // large data: a part of it; an earlier pack: not known, and not held against the build
        m.built.as_mut().unwrap()[0].bytes = 40 << 30;
        let large: u64 = m.built.as_ref().unwrap().iter().map(|f| f.bytes).sum();
        assert_eq!(room(&m), Some(large + large / MARGIN_PART));
        m.built = None;
        fs::write(packed.join(MANIFEST), serde_json::to_vec(&m).unwrap()).unwrap();
        assert_eq!(needs(0), None);
    }

    #[test]
    fn data_deleted_or_cut_short_after_the_build_is_not_built() {
        let dir = tempfile::tempdir().unwrap();
        let (packed, data) = built(dir.path());
        fs::write(data.join(INDEX_DIR).join("meta.json"), b"{").unwrap();
        assert!(!is_built(&packed, &data), "an index file of another size");
        build(&packed, &data, |_| {}).unwrap();
        fs::remove_file(data.join(CONTENT_DB)).unwrap();
        assert!(!is_built(&packed, &data), "content.db missing");
        build(&packed, &data, |_| {}).unwrap();
        File::create(data.join(CONTENT_DB)).unwrap();
        assert!(!is_built(&packed, &data), "content.db emptied");
        build(&packed, &data, |_| {}).unwrap();
        // data that is there but cannot be opened: the app takes the mark away and builds again
        unbuild(&data).unwrap();
        assert!(!is_built(&packed, &data));
        unbuild(&data).unwrap();
        // a mark that cannot be taken away is an error, not data left marked built in silence
        fs::create_dir(data.join(BUILT)).unwrap();
        assert!(unbuild(&data).is_err());
    }

    #[test]
    fn a_second_build_of_the_same_folder_is_refused_while_one_runs() {
        let dir = tempfile::tempdir().unwrap();
        let (packed, data) = built(dir.path());
        let held = File::create(data.join(LOCK)).unwrap();
        held.lock().unwrap();
        assert!(matches!(
            build(&packed, &data, |_| {}),
            Err(DataError::Busy)
        ));
        // the running build's data is untouched
        assert!(is_built(&packed, &data));
        held.unlock().unwrap();
        build(&packed, &data, |_| {}).unwrap();
    }

    #[test]
    fn a_new_pack_ships_no_file_of_an_earlier_one() {
        let dir = tempfile::tempdir().unwrap();
        let (db, index) = source(dir.path());
        let packed = dir.path().join("packed");
        pack(&db, &index, &packed, 3, 0).unwrap();
        fs::write(packed.join(INDEX_DIR).join("old.zst"), b"x").unwrap();
        pack(&db, &index, &packed, 3, 0).unwrap();
        assert!(!packed.join(INDEX_DIR).join("old.zst").exists());
    }

    #[test]
    fn a_build_keeps_other_files_of_the_data_folder() {
        let dir = tempfile::tempdir().unwrap();
        let (db, index) = source(dir.path());
        let packed = dir.path().join("packed");
        pack(&db, &index, &packed, 3, 0).unwrap();
        let data = dir.path().join("data");
        fs::create_dir_all(&data).unwrap();
        fs::write(data.join("user.db"), b"mine").unwrap();
        build(&packed, &data, |_| {}).unwrap();
        build(&packed, &data, |_| {}).unwrap();
        assert_eq!(fs::read(data.join("user.db")).unwrap(), b"mine");
    }

    #[test]
    fn another_manifest_is_not_built() {
        let dir = tempfile::tempdir().unwrap();
        let (db, index) = source(dir.path());
        let packed = dir.path().join("packed");
        pack(&db, &index, &packed, 3, 0).unwrap();
        let data = dir.path().join("data");
        build(&packed, &data, |_| {}).unwrap();
        let mut m = read_manifest(&packed).unwrap();
        m.content.tables.insert("node".into(), 501);
        fs::write(
            packed.join(MANIFEST),
            serde_json::to_vec_pretty(&m).unwrap(),
        )
        .unwrap();
        assert!(!is_built(&packed, &data));
        assert!(matches!(
            build(&packed, &data, |_| {}),
            Err(DataError::Check(_))
        ));
    }

    #[test]
    fn pack_records_the_sums_of_the_built_files_and_the_build_matches_them() {
        let dir = tempfile::tempdir().unwrap();
        let (db, index) = source(dir.path());
        let packed = dir.path().join("packed");
        let m = pack(&db, &index, &packed, 3, 0).unwrap();
        let built = m.built.clone().expect("pack records the built files");
        let names: Vec<&str> = built.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "content.db",
                "index/.tantivy-meta.lock",
                "index/meta.json",
                "index/z.store"
            ]
        );
        // pack's own build is gone, and the manifest on the disk is the one returned
        assert!(!packed.join(PACK_BUILD).exists());
        assert_eq!(read_manifest(&packed).unwrap(), m);
        let data = dir.path().join("data");
        build(&packed, &data, |_| {}).unwrap();
        for f in &built {
            let p = data.join(&f.name);
            assert_eq!(xxh3_file(&p).unwrap(), f.xxh3, "{}", f.name);
            assert_eq!(fs::metadata(&p).unwrap().len(), f.bytes, "{}", f.name);
        }
        assert_eq!(verify(&data).unwrap(), Verdict::Matches);
        // the build is deterministic: a second pack of the same sources records the same sums
        let again = pack(&db, &index, &dir.path().join("packed2"), 3, 0).unwrap();
        assert_eq!(again.built, m.built);
    }

    /// Writes `bytes` over a file at `at`, keeping its size.
    fn overwrite(p: &Path, at: u64, bytes: &[u8]) {
        use std::io::{Seek, SeekFrom};
        let mut f = fs::OpenOptions::new().write(true).open(p).unwrap();
        f.seek(SeekFrom::Start(at)).unwrap();
        f.write_all(bytes).unwrap();
    }

    #[test]
    fn built_data_damaged_after_its_build_is_found_by_its_sums() {
        let dir = tempfile::tempdir().unwrap();
        let (packed, data) = built(dir.path());
        let db = data.join(CONTENT_DB);
        let half = fs::metadata(&db).unwrap().len() / 2;
        overwrite(&db, half, &[0xAB; 64]);
        // the size is the same: the cheap check at start still says built; the sums do not
        assert!(is_built(&packed, &data));
        assert_eq!(
            verify(&data).unwrap(),
            Verdict::Differs(vec![CONTENT_DB.into()])
        );
        build(&packed, &data, |_| {}).unwrap();
        assert_eq!(verify(&data).unwrap(), Verdict::Matches);
        // an index file of another size or missing is named too
        fs::write(data.join(INDEX_DIR).join("z.store"), [7_u8; 99]).unwrap();
        fs::remove_file(data.join(INDEX_DIR).join("meta.json")).unwrap();
        assert_eq!(
            verify(&data).unwrap(),
            Verdict::Differs(vec!["index/meta.json".into(), "index/z.store".into()])
        );
        // no built.json: nothing to verify against
        unbuild(&data).unwrap();
        assert!(verify(&data).is_err());
    }

    #[test]
    fn a_build_that_differs_from_the_record_fails_and_leaves_no_built_mark() {
        let dir = tempfile::tempdir().unwrap();
        let (packed, data) = built(dir.path());
        let mut m = read_manifest(&packed).unwrap();
        let built = m.built.as_mut().unwrap();
        built[0].xxh3 = "0".repeat(32);
        built[3].bytes += 1;
        fs::write(
            packed.join(MANIFEST),
            serde_json::to_vec_pretty(&m).unwrap(),
        )
        .unwrap();
        let e = build(&packed, &data, |_| {}).unwrap_err();
        assert!(
            matches!(&e, DataError::Mismatch(names) if names == "content.db, index/z.store"),
            "{e}"
        );
        assert!(!is_built(&packed, &data));
        assert!(!data.join(BUILDING).exists());
    }

    // a manifest of an earlier pack, without the sums: built as before, not verified; one with them is another
    // manifest, so data built from the earlier one is built again once
    #[test]
    fn a_manifest_without_the_sums_builds_and_is_not_verified() {
        let dir = tempfile::tempdir().unwrap();
        let (db, index) = source(dir.path());
        let packed = dir.path().join("packed");
        let mut m = pack(&db, &index, &packed, 3, 0).unwrap();
        let with = fs::read(packed.join(MANIFEST)).unwrap();
        m.built = None;
        let without = serde_json::to_vec_pretty(&m).unwrap();
        assert!(!String::from_utf8_lossy(&without).contains("built"));
        fs::write(packed.join(MANIFEST), &without).unwrap();
        let data = dir.path().join("data");
        build(&packed, &data, |_| {}).unwrap();
        assert!(is_built(&packed, &data));
        assert_eq!(verify(&data).unwrap(), Verdict::Unrecorded);
        fs::write(packed.join(MANIFEST), &with).unwrap();
        assert!(!is_built(&packed, &data));
        build(&packed, &data, |_| {}).unwrap();
        assert_eq!(verify(&data).unwrap(), Verdict::Matches);
    }

    /// The files of a source as the release's archive has them (scripts/data-archive.sh), in the order given.
    fn archive(dir: &Path, files: &[(&str, &Path)]) -> PathBuf {
        let to = dir.join("talib-data.tar.zst");
        let mut tar = tar::Builder::new(zstd::Encoder::new(File::create(&to).unwrap(), 3).unwrap());
        for (name, file) in files {
            tar.append_path_with_name(file, name).unwrap();
        }
        tar.into_inner().unwrap().finish().unwrap();
        to
    }

    #[test]
    fn a_build_of_the_archive_is_as_its_manifest_says() {
        let dir = tempfile::tempdir().unwrap();
        let (db, index) = source(dir.path());
        let meta = index.join("meta.json");
        let packed = archive(
            dir.path(),
            &[("data/content.db", &db), ("data/index/meta.json", &meta)],
        );
        assert!(is_archive(&packed) && is_there(&packed));
        let scratch = dir.path().join("scratch");
        let m = describe(&packed, &scratch).unwrap();
        assert!(!scratch.exists(), "nothing is left of the first start made");
        assert_eq!(m.content.source_sha256, sha256_file(&db).unwrap());
        assert_eq!(m.content.tables["node"], 500);
        assert!(m.content.indexes.is_empty(), "they are in it");
        assert_eq!(m.built.as_ref().unwrap().len(), 2);

        let data = dir.path().join("data");
        let text = serde_json::to_vec(&m).unwrap();
        build_as(&m, &text, &packed, &data, |_| {}).unwrap();
        assert_eq!(rows_of(&data.join(CONTENT_DB)), rows_of(&db));
        assert_eq!(
            fs::read(data.join(INDEX_DIR).join("meta.json")).unwrap(),
            fs::read(&meta).unwrap()
        );
        assert_eq!(fs::read(data.join(BUILT)).unwrap(), text);
        assert_eq!(verify(&data).unwrap(), Verdict::Matches);

        // files in another order, or one missing, are not the archive described
        for other in [
            vec![
                ("data/index/meta.json", meta.as_path()),
                ("data/content.db", &db),
            ],
            vec![("data/content.db", &db)],
        ] {
            let packed = archive(dir.path(), &other);
            let e = build_as(&m, &text, &packed, &data, |_| {}).unwrap_err();
            assert!(matches!(e, DataError::Check(_)), "{e}");
            assert!(!data.join(BUILT).exists());
        }
        // nor is a file cut short
        let whole = fs::read(archive(dir.path(), &[("data/content.db", &db)])).unwrap();
        fs::write(&packed, &whole[..whole.len() / 2]).unwrap();
        assert!(build_as(&m, &text, &packed, &data, |_| {}).is_err());
        assert!(!is_whole(&packed));
    }

    // the manifest in the app is that of the archive data/SOURCE.md names
    #[test]
    fn the_archives_manifest_is_of_the_data_published() {
        let source = include_str!("../../../data/SOURCE.md");
        assert!(source.contains(&format!("'{}  {}'", ARCHIVE.sha256, ARCHIVE.name)));
        assert!(ARCHIVE.url.ends_with(ARCHIVE.name) && source.contains(ARCHIVE.url));
        let m = read_manifest(Path::new(ARCHIVE.name)).unwrap();
        let mut files = vec![(m.content.sha256.clone(), format!("data/{CONTENT_DB}"))];
        files.extend(
            m.index
                .iter()
                .map(|f| (f.sha256.clone(), format!("data/index/{}", f.name))),
        );
        let named: Vec<(String, String)> = source
            .lines()
            .filter_map(|l| l.trim().split_once("  data/"))
            .map(|(sum, name)| (sum.to_owned(), format!("data/{name}")))
            .collect();
        assert_eq!(files, named);
        assert!(room(&m).unwrap() > m.content.bytes);
        // not fetched yet: it is not there, and nothing is built
        assert!(!is_there(Path::new("/nowhere/talib-data-1.tar.zst")));
        assert!(!is_built(Path::new(ARCHIVE.name), Path::new("/nowhere")));
    }

    fn compress_bytes(bytes: &[u8], to: &Path) {
        fs::write(to, zstd::encode_all(bytes, 3).unwrap()).unwrap();
    }

    #[test]
    fn the_first_start_prepares_the_dictionary_and_pack_never_ships_it() {
        use crate::search::tantivy_index::{DICT_RAW, TantivyIndex, build as build_index};
        let dir = tempfile::tempdir().unwrap();
        let (db, _) = source(dir.path());
        let index = dir.path().join("realindex");
        let mem = crate::search::testdata::toy();
        build_index(&index, &mem, 5).unwrap();
        TantivyIndex::prepare(&index).unwrap();
        let packed = dir.path().join("packed");
        let manifest = pack(&db, &index, &packed, 3, 0).unwrap();
        assert!(manifest.index.iter().all(|f| f.name != DICT_RAW));
        assert!(
            !packed
                .join(INDEX_DIR)
                .join(format!("{DICT_RAW}.zst"))
                .exists()
        );
        let data = dir.path().join("data");
        build(&packed, &data, |_| {}).unwrap();
        let built = data.join(INDEX_DIR);
        assert!(built.join(DICT_RAW).is_file());
        assert!(!built.join(format!("{DICT_RAW}.tmp")).exists());
        let opened = TantivyIndex::open(&built).unwrap();
        assert_eq!(opened.token_count(), mem.tokens.len());
        assert!(is_built(&packed, &data));
        // a dict.bin that is not this index's (an earlier layout, another index) would be passed over at every
        // start: the data is built again, so it is made anew
        let dict = built.join(DICT_RAW);
        // (the prepared file is read-only: it is replaced, not written in place)
        fs::remove_file(&dict).unwrap();
        fs::write(&dict, b"TDICT\x00\x00\x01 an earlier layout").unwrap();
        assert!(!is_built(&packed, &data), "a dict.bin of another layout");
        fs::remove_file(&dict).unwrap();
        assert!(!is_built(&packed, &data), "dict.bin missing");
        build(&packed, &data, |_| {}).unwrap();
        assert!(is_built(&packed, &data));
    }
}
