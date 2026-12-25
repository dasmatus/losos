//! What live editing knows about a file, and which files it opens.

use super::Limit;
use alloc::string::String;
use alloc::vec::Vec;
use losos_convert::Index;
use serde::{Deserialize, Serialize};

/// A file or folder's integer id in the cloud.
pub type FileId = i64;

/// What the store knows about a file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, set(owner, folder, size), edit(etag), take(id, name), build)]
#[serde(rename_all = "camelCase")]
pub struct FileInfo {
    id: FileId,
    /// The LosOS Login name of the person whose files these are.
    owner: String,
    name: String,
    /// The folder it is in, if any.
    parent: Option<FileId>,
    folder: bool,
    size: u64,
    etag: String,
}

/// Why a file is not one to edit together.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Unopenable {
    #[error("no such file")]
    NotFound,
    #[error("this is a folder")]
    Folder,
    #[error("the file is not text")]
    NotText,
    #[error("the file is too large to edit together")]
    TooLarge,
    #[error("not a valid document")]
    BadKey,
    #[error("the file could not be read")]
    Unreadable,
}

impl FileInfo {
    /// Whether the file may be read as text; `packed` is the archive's cap
    /// when it is a packed Office document.
    ///
    /// # Errors
    /// Why not: it is a folder, or too large.
    pub fn openable(&self, packed: Option<usize>) -> Result<(), Unopenable> {
        if self.folder {
            return Err(Unopenable::Folder);
        }
        // A packed document's size counts its pictures; the document inside
        // meets the text limit once unpacked.
        if self.size.index() > packed.unwrap_or(Limit::Text.get()) {
            return Err(Unopenable::TooLarge);
        }
        Ok(())
    }

    /// The file's bytes as the text to edit.
    ///
    /// # Errors
    /// Why not: it is too large, or not text.
    pub fn text(bytes: Vec<u8>) -> Result<String, Unopenable> {
        if bytes.len() > Limit::Text.get() {
            return Err(Unopenable::TooLarge);
        }
        let text = String::from_utf8(bytes).map_err(|_| Unopenable::NotText)?;
        if text.contains('\0') {
            return Err(Unopenable::NotText);
        }
        Ok(text)
    }
}
