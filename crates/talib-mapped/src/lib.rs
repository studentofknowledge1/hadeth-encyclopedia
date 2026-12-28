//! The bytes of a file, read-only: mapped where the system allows it, read into memory otherwise. A mapped file costs
//! the program only the pages it reads, and the system can drop those again when memory is short, as it does with any
//! file it caches; read into memory, every byte stays until the program ends.
//!
//! This is the workspace's only `unsafe` code: one call, in [`FileBytes::map`]. A mapping is sound only while nothing
//! changes the file: a write in place would change bytes the program holds as unchanging, and a truncation would make
//! reading them fault. So map only a file that is
//! - written whole to a temporary file and then renamed into place: a rename gives the name to the new file, and the
//!   mapped one is kept, unchanged, until it is unmapped;
//! - never opened for writing afterwards: on Unix [`seal`] makes it read-only (on Windows the system itself refuses to
//!   shorten a file while it is mapped).
//!
//! What the bytes say is still the caller's to check: a mapped file is as untrusted as a read one.

use std::fmt;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::ops::Deref;
use std::path::Path;

use memmap2::Mmap;

/// A file's bytes, mapped or read.
pub struct FileBytes(Inner);

enum Inner {
    Mapped(Mmap),
    Read(Vec<u8>),
}

impl FileBytes {
    /// The bytes of `file`, mapped read-only. Read into memory instead when the system cannot map it, or when it is
    /// empty (no mapping has length 0).
    ///
    /// Only for a file the program never rewrites in place: see the crate's documentation.
    ///
    /// # Errors
    /// When the file cannot be read.
    pub fn map(file: &File) -> io::Result<Self> {
        if file.metadata()?.len() == 0 {
            return Ok(Self(Inner::Read(Vec::new())));
        }
        match map_unchanging(file) {
            Ok(m) => Ok(Self(Inner::Mapped(m))),
            Err(_) => Self::read(file),
        }
    }

    /// The bytes of `file`, read into memory from its start.
    ///
    /// # Errors
    /// When the file cannot be read.
    pub fn read(mut file: &File) -> io::Result<Self> {
        file.seek(SeekFrom::Start(0))?;
        let mut out = Vec::new();
        file.read_to_end(&mut out)?;
        Ok(Self(Inner::Read(out)))
    }

    /// Whether the bytes are a mapping of the file (not a copy in memory).
    #[must_use]
    pub fn is_mapped(&self) -> bool {
        matches!(self.0, Inner::Mapped(_))
    }
}

/// The one exception to the workspace's ban on `unsafe` code.
#[allow(unsafe_code)]
fn map_unchanging(file: &File) -> io::Result<Mmap> {
    // SAFETY: `Mmap::map` is unsafe because the mapped bytes are shared with the file: if anything changed the file
    // while it is mapped, the `&[u8]` handed out would change under its borrow (undefined behaviour), or fault if the
    // file were shortened. `FileBytes::map` is used only on files that nothing changes once written: they are
    // written to a temporary file and renamed into place (the mapping keeps the file it was made from), and sealed
    // read-only (`seal`). The mapping is read-only (`PROT_READ`): the program cannot write through it.
    unsafe { Mmap::map(file) }
}

impl From<Vec<u8>> for FileBytes {
    fn from(bytes: Vec<u8>) -> Self {
        Self(Inner::Read(bytes))
    }
}

impl Deref for FileBytes {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        match &self.0 {
            Inner::Mapped(m) => m,
            Inner::Read(v) => v,
        }
    }
}

impl fmt::Debug for FileBytes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let how = if self.is_mapped() { "mapped" } else { "read" };
        write!(f, "FileBytes({} bytes, {how})", self.len())
    }
}

/// Makes the file at `path` read-only, so that it is not opened for writing by mistake while it may be mapped. On
/// Unix only: elsewhere it does nothing. Renaming another file over it, or removing it, still works (they change the
/// folder, not the file).
///
/// # Errors
/// When the permissions cannot be changed.
pub fn seal(path: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o444))?;
    }
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn file_with(dir: &Path, name: &str, bytes: &[u8]) -> std::path::PathBuf {
        let path = dir.join(name);
        File::create(&path).unwrap().write_all(bytes).unwrap();
        path
    }

    // a dictionary of 120 MB in a failed assertion or a log: its size, not its bytes
    #[test]
    fn the_debug_form_gives_the_size_not_the_bytes() {
        let bytes = FileBytes::from(vec![7_u8; 3]);
        assert_eq!(format!("{bytes:?}"), "FileBytes(3 bytes, read)");
    }

    #[test]
    fn a_file_is_mapped_with_its_bytes() {
        let dir = tempfile::tempdir().unwrap();
        let path = file_with(dir.path(), "a", b"some bytes");
        let bytes = FileBytes::map(&File::open(&path).unwrap()).unwrap();
        assert_eq!(&*bytes, b"some bytes");
        assert!(bytes.is_mapped());
    }

    #[test]
    fn an_empty_file_is_read_not_mapped() {
        let dir = tempfile::tempdir().unwrap();
        let path = file_with(dir.path(), "empty", b"");
        let bytes = FileBytes::map(&File::open(&path).unwrap()).unwrap();
        assert!(bytes.is_empty() && !bytes.is_mapped());
    }

    #[test]
    fn reading_starts_at_the_beginning_of_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = file_with(dir.path(), "a", b"0123456789");
        let mut file = File::open(&path).unwrap();
        file.read_exact(&mut [0; 4]).unwrap();
        let bytes = FileBytes::read(&file).unwrap();
        assert_eq!(&*bytes, b"0123456789");
        assert!(!bytes.is_mapped());
    }

    /// The rule the mapping relies on: a file renamed over a mapped one leaves the mapped bytes as they were.
    #[test]
    fn a_file_renamed_over_a_mapped_one_leaves_the_mapping_unchanged() {
        let dir = tempfile::tempdir().unwrap();
        let path = file_with(dir.path(), "dict", b"the first");
        let bytes = FileBytes::map(&File::open(&path).unwrap()).unwrap();
        let tmp = file_with(dir.path(), "dict.tmp", b"the second, longer");
        if std::fs::rename(&tmp, &path).is_ok() {
            // (Windows refuses to replace a mapped file: the rename fails and the mapping is untouched all the same)
            assert_eq!(std::fs::read(&path).unwrap(), b"the second, longer");
        }
        assert_eq!(&*bytes, b"the first");
    }

    #[test]
    fn a_sealed_file_is_read_only_and_can_still_be_replaced() {
        let dir = tempfile::tempdir().unwrap();
        let path = file_with(dir.path(), "dict", b"sealed");
        seal(&path).unwrap();
        if cfg!(unix) {
            assert!(std::fs::metadata(&path).unwrap().permissions().readonly());
            let tmp = file_with(dir.path(), "dict.tmp", b"new");
            std::fs::rename(&tmp, &path).unwrap();
            assert_eq!(std::fs::read(&path).unwrap(), b"new");
        }
    }

    #[test]
    fn bytes_in_memory_are_not_mapped() {
        let bytes = FileBytes::from(vec![1, 2, 3]);
        assert_eq!(&*bytes, &[1, 2, 3]);
        assert_eq!(format!("{bytes:?}"), "FileBytes(3 bytes, read)");
    }
}
