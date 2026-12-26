//! What the machine's environment did.

use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use crate::Broken;

/// One entry of a directory listing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DirEntry {
    name: String,
    kind: String,
    size: u64,
}

impl DirEntry {
    /// An entry called `name`.
    #[must_use]
    pub fn new(name: impl Into<String>, kind: impl Into<String>, size: u64) -> Self {
        Self {
            name: name.into(),
            kind: kind.into(),
            size,
        }
    }

    /// Its name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// "file", "dir", "symlink" or "other".
    #[must_use]
    pub fn kind(&self) -> &str {
        &self.kind
    }

    /// Its size in bytes.
    #[must_use]
    pub fn size(&self) -> u64 {
        self.size
    }
}

/// What the machine's environment did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum EnvAnswer {
    /// The result of a command.
    Exec {
        exit_code: Option<i32>,
        signal: Option<i32>,
        stdout: String,
        stderr: String,
        timed_out: bool,
        truncated: bool,
    },
    /// Part of a file.
    ReadFile {
        content: String,
        size: u64,
        offset: u64,
        truncated: bool,
    },
    /// Bytes written.
    WriteFile { bytes: usize },
    /// A directory listing.
    ListDir {
        entries: Vec<DirEntry>,
        truncated: bool,
    },
    /// It could not be done.
    Error { message: String },
}

impl EnvAnswer {
    /// The serialized answer.
    ///
    /// # Errors
    /// It does not serialize.
    pub fn pack(&self) -> Result<Vec<u8>, Broken> {
        serde_json::to_vec(self).map_err(|_| Broken::Unreadable)
    }

    /// Read an answer.
    ///
    /// # Errors
    /// It does not read.
    pub fn unpack(body: &[u8]) -> Result<Self, Broken> {
        serde_json::from_slice(body).map_err(|_| Broken::Unreadable)
    }
}
