//! A folder of documents: how its ids name files, which sibling a relative
//! name reaches, and what a new file is called when its name is taken.

use crate::file_name::FileName;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt::Write as _;

/// How creating a file treats a name that is taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CreateMode {
    /// Pick a free name next to it ("Report (2).docx").
    Unique,
    /// Refuse.
    Exact,
    /// Replace the file that is there.
    Overwrite,
}

impl CreateMode {
    /// The name to write under, or `None` when the taken name is refused.
    pub fn free_name(self, name: &str, mut taken: impl FnMut(&str) -> bool) -> Option<String> {
        match self {
            CreateMode::Exact if taken(name) => None,
            CreateMode::Overwrite | CreateMode::Exact => Some(name.to_string()),
            CreateMode::Unique => {
                let mut candidate = name.to_string();
                let mut number = 2;
                while taken(&candidate) {
                    candidate = FileName::numbered(name, number);
                    number += 1;
                }
                Some(candidate)
            }
        }
    }
}

/// A file's id in a folder: its path under the folder, hex-encoded, so an id
/// names one file and nothing outside the folder can be named at all.
pub struct FolderId;

impl FolderId {
    /// The id of the file at `relative` (`/`-separated) under the folder.
    #[must_use]
    pub fn of(relative: &str) -> String {
        relative.bytes().fold(String::new(), |mut out, byte| {
            let _ = write!(out, "{byte:02x}");
            out
        })
    }

    /// The components of the path an id names, each a valid file name, or
    /// `None` for an id that names no file under the folder.
    #[must_use]
    pub fn components(id: &str) -> Option<Vec<String>> {
        if id.is_empty() || !id.len().is_multiple_of(2) {
            return None;
        }
        let bytes = (0..id.len())
            .step_by(2)
            .map(|at| u8::from_str_radix(&id[at..at + 2], 16))
            .collect::<Result<Vec<u8>, _>>()
            .ok()?;
        let text = String::from_utf8(bytes).ok()?;
        if text.split('/').next() == Some(".") {
            return None;
        }
        Sibling::components(&text)
    }
}

/// A file named by a relative path from another file's folder.
pub struct Sibling;

impl Sibling {
    /// The components of a plain relative name, or `None` when it has a
    /// backslash, an absolute root, a `..`, an invalid name or nothing at all.
    #[must_use]
    pub fn components(relative: &str) -> Option<Vec<String>> {
        if relative.is_empty() || relative.contains('\\') || relative.starts_with('/') {
            return None;
        }
        let parts: Vec<String> = relative
            .split('/')
            .filter(|part| !part.is_empty() && *part != ".")
            .map(ToString::to_string)
            .collect();
        (!parts.is_empty() && parts.iter().all(|part| FileName::valid(part))).then_some(parts)
    }
}

/// What tells one state of a file on disk from the next.
pub struct FileVersion;

impl FileVersion {
    /// The version of a file changed `nanos` after 1970 and `size` bytes long.
    #[must_use]
    pub fn of(nanos: u128, size: u64) -> String {
        format!("{nanos:x}-{size:x}")
    }
}

#[cfg(test)]
mod tests;
