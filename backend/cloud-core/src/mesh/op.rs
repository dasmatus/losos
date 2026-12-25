//! The requests one box makes of another, and a file's bytes in an answer.

use super::MeshError;
use crate::collab::{FileId, Perm};
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// A request one box makes of another.
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Op {
    /// Owner's box to recipient's: a share for someone there.
    Offer {
        share: String,
        owner: String,
        owner_name: String,
        recipient: String,
        name: String,
        file: FileId,
        folder: bool,
        size: u64,
        perm: Perm,
    },
    /// Owner's box: the share is gone.
    Revoke { share: String },
    /// Owner's box: the share now allows this.
    Perm { share: String, perm: Perm },
    /// Recipient's box: the person took it.
    Accept { share: String },
    /// Recipient's box: the person turned it down.
    Decline { share: String },
    /// Recipient's box: carry this text file's document on the link.
    Open { share: String, file: FileId },
    /// Recipient's box: stop carrying it.
    Close { share: String, file: FileId },
    /// Recipient's box: what is in the shared folder (or a folder in it).
    List {
        share: String,
        folder: Option<FileId>,
    },
    /// Recipient's box: a file's bytes.
    Read { share: String, file: FileId },
    /// Recipient's box: a file's name and size.
    Stat { share: String, file: FileId },
}

/// The answer to [`Op::Read`]: the file whole, its bytes in base64.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileReply;

impl FileReply {
    /// The largest file another box may read through a link in one piece.
    #[must_use]
    pub const fn limit() -> u64 {
        16 * 1024 * 1024
    }

    #[must_use]
    pub fn encode(name: &str, size: u64, bytes: &[u8]) -> Value {
        json!({ "name": name, "size": size, "data": STANDARD.encode(bytes) })
    }

    /// The file's name and bytes.
    ///
    /// # Errors
    /// [`MeshError::Protocol`] when the bytes are not base64.
    pub fn decode(reply: &Value) -> Result<(String, Vec<u8>), MeshError> {
        let name = reply["name"].as_str().unwrap_or("file").to_string();
        let data = STANDARD
            .decode(reply["data"].as_str().unwrap_or(""))
            .map_err(|_| MeshError::Protocol)?;
        Ok((name, data))
    }
}
