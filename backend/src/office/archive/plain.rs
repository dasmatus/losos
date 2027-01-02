//! The document inside a file of any kind, without its archive.

use super::{is_packed, unpack, ArchiveError, Kind, MemberName};
use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};

/// Reads a file as its plain document, packed or not.
pub struct Plain;

impl Plain {
    /// The document in `raw`, the bytes of the file `name`: unpacked and
    /// checked when it is a packed one, else `raw` as it is.
    /// # Errors
    /// When a packed file is not a valid package.
    pub fn read(name: &str, raw: Vec<u8>) -> Result<Vec<u8>, ArchiveError> {
        if is_packed(name) {
            unpack(&raw).map(|package| package.into_document().into_bytes())
        } else {
            Ok(raw)
        }
    }

    /// At most `cap` bytes of the document in the packed file at `path`. The
    /// document comes before the pictures, which are neither unpacked nor
    /// checked: for reading words, not for opening the file.
    #[must_use]
    pub fn peek(path: &Path, cap: usize) -> Option<Vec<u8>> {
        let kind = Kind::from_ext(&path.extension()?.to_str()?.to_ascii_lowercase())?;
        let mut xz = Command::new("xz")
            .args(["--decompress", "--stdout"])
            .stdin(File::open(path).ok()?)
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let document = xz
            .stdout
            .take()
            .and_then(|tar| Self::member(tar, kind, cap));
        // It still has the pictures to unpack, and nobody reads them.
        let _ = xz.kill();
        let _ = xz.wait();
        document
    }

    /// At most `cap` bytes of the document in the file at `path`, packed or
    /// not; see [`Self::peek`].
    #[must_use]
    pub fn file(path: &Path, cap: usize) -> Option<Vec<u8>> {
        if path.file_name()?.to_str().is_some_and(is_packed) {
            return Self::peek(path, cap);
        }
        let mut text = Vec::new();
        let file = File::open(path).ok()?;
        file.take(cap as u64).read_to_end(&mut text).ok()?;
        Some(text)
    }

    fn member(tar: impl Read, kind: Kind, cap: usize) -> Option<Vec<u8>> {
        // The two members before it have a megabyte at most, so a file that
        // unpacks to more than this before its document has none.
        let mut archive = tar::Archive::new(tar.take(cap as u64 + (2 << 20)));
        // `mimetype` and `manifest.json` are the two members before it.
        for entry in archive.entries().ok()?.take(3) {
            let entry = entry.ok()?;
            if entry.path_bytes().as_ref() == MemberName::document(kind).as_bytes() {
                let mut text = Vec::new();
                entry.take(cap as u64).read_to_end(&mut text).ok()?;
                return Some(text);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests;
