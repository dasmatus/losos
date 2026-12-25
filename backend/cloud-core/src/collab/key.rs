//! Which document, and the names its saved state goes by.

use super::FileId;
use alloc::format;
use alloc::string::String;

/// Which document.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DocKey {
    /// A file on this box.
    File(FileId),
    /// This box's copy of a file shared from another box: the share's id
    /// and the file's id there.
    Copy(String, FileId),
}

impl DocKey {
    /// The name of the document's saved file with this extension: `f<id>`
    /// for a file here, `c<share>-<file>` for a copy.
    #[must_use]
    pub fn file_name(&self, ext: &str) -> String {
        match self {
            DocKey::File(id) => format!("f{id}.{ext}"),
            // Share ids are random letters and digits, so they are safe in
            // a file name; anything else is refused.
            DocKey::Copy(share, file) => format!("c{share}-{file}.{ext}"),
        }
    }

    /// Whether the key is safe to name a file by.
    #[must_use]
    pub fn valid(&self) -> bool {
        match self {
            DocKey::File(_) => true,
            DocKey::Copy(share, _) => {
                !share.is_empty()
                    && share.len() <= 64
                    && share.bytes().all(|b| b.is_ascii_alphanumeric())
            }
        }
    }

    /// The owner's file id in the name of a saved copy of `share`'s.
    #[must_use]
    pub fn copy_named(share: &str, file_name: &str) -> Option<FileId> {
        file_name
            .strip_prefix(&format!("c{share}-"))?
            .strip_suffix(".ydoc")?
            .parse()
            .ok()
    }
}
