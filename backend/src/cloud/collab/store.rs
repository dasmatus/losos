//! What live editing needs from the cloud's file store.
//!
//! The cloud's `Store` implements this in `store_impl.rs`; tests use
//! `MemStore`. Ids are the cloud's integer file ids, and an `ETag` changes on
//! every write.

use std::io;

use super::room::MAX_TEXT;
use crate::cloud::convert::Index;
use crate::office::archive::MAX_PACKED;

/// A file or folder's integer id in the cloud.
pub type FileId = i64;

/// What the store knows about a file.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileInfo {
    pub id: FileId,
    /// The LosOS Login name of the person whose files these are.
    pub owner: String,
    pub name: String,
    /// The folder it is in, if any.
    pub parent: Option<FileId>,
    pub folder: bool,
    pub size: u64,
    pub etag: String,
}

impl FileInfo {
    /// Whether the file is small enough to read as text. A packed Office
    /// document's size counts its pictures, so it is held to the archive's
    /// cap; the document inside meets the text limit once unpacked.
    pub(crate) fn may_open(&self) -> bool {
        let packed = crate::office::archive::is_packed(&self.name);
        let cap = if packed { MAX_PACKED } else { MAX_TEXT };
        self.size.index() <= cap
    }
}

/// What a person may do with a file.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum Perm {
    None,
    Read,
    Edit,
}

/// Why a write did not happen.
#[derive(Debug, thiserror::Error)]
pub enum WriteError {
    /// Someone else wrote first; the file's `ETag` is now this.
    #[error("the file changed (now {0})")]
    Conflict(String),
    #[error(transparent)]
    Io(#[from] io::Error),
}

/// The store, as live editing sees it. Calls block; callers run them off
/// the async runtime.
pub trait CollabStore: Send + Sync + 'static {
    /// # Errors
    /// The file cannot be read or written.
    fn stat(&self, file: FileId) -> io::Result<Option<FileInfo>>;
    /// What `login` may do with `file`. A login of the form `name@box` is a
    /// person on another box; the mesh share decides for them.
    fn access(&self, login: &str, file: FileId) -> Perm;
    /// # Errors
    /// The file cannot be read or written.
    fn read(&self, file: FileId) -> io::Result<Vec<u8>>;
    /// Write the file if its `ETag` is still `if_match`; the new `ETag`.
    /// # Errors
    /// The file cannot be read or written.
    fn write(
        &self,
        file: FileId,
        bytes: &[u8],
        if_match: &str,
        by: &str,
    ) -> Result<String, WriteError>;
    /// The files and folders directly inside a folder.
    /// # Errors
    /// The file cannot be read or written.
    fn list(&self, folder: FileId) -> io::Result<Vec<FileInfo>>;
}

#[cfg(test)]
mod memory;
#[cfg(test)]
pub(crate) use memory::MemStore;
