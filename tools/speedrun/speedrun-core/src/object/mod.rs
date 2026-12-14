//! The four object kinds (chunk, blob, tree, commit) and file modes.
//!
//! Files: `codec` encodes, decodes and names objects, `cursor` reads
//! encoded bytes.

mod codec;
mod cursor;

use alloc::{string::String, vec::Vec};
use cursor::*;

use crate::hash::ObjectId;

/// One tree entry. `mode` carries the git-style type bits:
/// `0o100644`/`0o100755` for files, `0o120000` for a symlink (whose
/// blob is the target text) and `0o040000` for a subtree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeEntry {
    pub name: String,
    pub mode: u32,
    pub id: ObjectId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Commit {
    pub tree: ObjectId,
    pub parents: Vec<ObjectId>,
    pub message: String,
    pub author: String,
    /// Seconds since the epoch. Supplied by the caller so the core
    /// stays clock-free — and so tests are reproducible.
    pub time: i64,
}

/// The four object kinds. Encoding is deterministic binary: a tag
/// byte, then fields length-prefixed big-endian. The same tree built
/// from the same files encodes to the same bytes on every machine,
/// which is what makes ids comparable across hosts in the first place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Object {
    /// Raw file bytes, one chunk of a blob.
    Chunk(Vec<u8>),
    /// A file: its chunk ids, in order.
    Blob(Vec<ObjectId>),
    /// A directory: entries sorted by name.
    Tree(Vec<TreeEntry>),
    /// A snapshot (auto-committed by the CLI) or a merge commit.
    Commit(Commit),
}

pub const MODE_FILE: u32 = 0o100644;
pub const MODE_EXEC: u32 = 0o100755;
pub const MODE_SYMLINK: u32 = 0o120000;
pub const MODE_DIR: u32 = 0o040000;
/// A gitlink (submodule) entry: `id` is not a speedrun object but
/// the referenced commit's SHA-1, zero-padded (see ObjectId helpers
/// in hash.rs). Exported back to git verbatim; checked out as an
/// empty directory, exactly like an uninitialised submodule.
pub const MODE_GITLINK: u32 = 0o160000;
