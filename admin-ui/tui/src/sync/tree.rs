//! What a pass compares: every path of a side, relative and with `/`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// A file or folder in the synced folder on this computer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Here {
    Folder,
    File(Stamp),
    /// A link, a socket and the like: left alone, and everything below it.
    Other,
}

/// How a file on this computer looked: a later look that finds the same
/// means it was not written since.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Stamp {
    pub(super) size: u64,
    /// Nanoseconds, as text, since JSON numbers end at 2^53.
    pub(super) modified: String,
}

/// A file or folder on the box.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct There {
    pub(super) folder: bool,
    pub(super) etag: String,
    pub(super) size: u64,
    /// Seconds since 1970.
    pub(super) modified: u64,
    /// The SHA-1 of the content, where the box knows it.
    pub(super) sha1: Option<String>,
}

/// What both sides agreed on after a pass.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Agreed {
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(super) folder: bool,
    pub(super) etag: String,
    #[serde(flatten)]
    pub(super) stamp: Stamp,
}

pub(super) type Tree<Entry> = BTreeMap<String, Entry>;

/// Questions about paths.
pub(super) struct Path;

impl Path {
    pub(super) fn parent(path: &str) -> Option<&str> {
        path.rsplit_once('/').map(|(parent, _)| parent)
    }

    /// Whether `path` is somewhere below `folder`.
    pub(super) fn below(path: &str, folder: &str) -> bool {
        path.strip_prefix(folder)
            .is_some_and(|rest| rest.starts_with('/'))
    }

    /// Every folder `path` is in, the nearest first.
    pub(super) fn parents(path: &str) -> impl Iterator<Item = &str> {
        std::iter::successors(Path::parent(path), |at| Path::parent(at))
    }
}
