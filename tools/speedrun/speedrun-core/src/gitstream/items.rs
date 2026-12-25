//! What a fast-export stream holds: blobs, commits, resets, and the
//! file changes and identities inside them.

use crate::prelude::*;
use alloc::{string::String, vec::Vec};

#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, new)]
pub struct Ident {
    name_email: String,
    time: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GitChange {
    Modify {
        mode: Mode,
        blob_mark: u64,
        path: String,
    },
    /// A submodule entry: the referenced commit's SHA-1, carried
    /// verbatim (it names a commit in another repository, so there
    /// is no blob payload in the stream to import).
    Gitlink {
        sha: [u8; 20],
        path: String,
    },
    /// `M <mode> inline <path>` + data block: content carried in
    /// the commit itself rather than as a marked blob.
    Inline {
        mode: Mode,
        path: String,
        data: Vec<u8>,
    },
    Delete {
        path: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExportItem {
    Blob {
        mark: u64,
        data: Vec<u8>,
    },
    Commit {
        reference: String,
        mark: Option<u64>,
        author: Option<Ident>,
        message: Vec<u8>,
        from: Option<u64>,
        merges: Vec<u64>,
        changes: Vec<GitChange>,
        delete_all: bool,
    },
    Reset {
        reference: String,
        from: Option<u64>,
    },
}
