//! The object kinds (chunk, blob, tree, commit, tag) and file modes.
//!
//! Files: `codec` encodes and names objects, `decode` reads them
//! back, `cursor` reads encoded bytes, `entry_name` checks the names
//! a tree holds.

mod codec;
mod cursor;
mod decode;
mod entry_name;

use alloc::{string::String, vec::Vec};
use cursor::Cursor;
pub use entry_name::{EntryName, EntryNames};

use crate::hash::ObjectId;
pub use crate::tag::Tag;

/// One tree entry.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(name), copy(mode, id), build)]
pub struct TreeEntry {
    name: String,
    mode: Mode,
    id: ObjectId,
}

#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(parents, message, author, time, git), copy(tree), build)]
pub struct Commit {
    tree: ObjectId,
    parents: Vec<ObjectId>,
    message: String,
    author: String,
    /// Seconds since the epoch. Supplied by the caller so the core
    /// stays clock-free — and so tests are reproducible.
    time: i64,
    /// For a commit from git: its bytes after the `tree` and `parent`
    /// lines, verbatim, so it exports back to the same SHA-1.
    git: Option<Vec<u8>>,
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
    /// An annotated tag imported from git.
    Tag(Tag),
}

/// A tree entry's type, with git's mode bits as the discriminant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u32)]
pub enum Mode {
    File = 0o100_644,
    Exec = 0o100_755,
    /// The blob holds the link's target text.
    Symlink = 0o120_000,
    Dir = 0o040_000,
    /// A submodule: `id` is the commit's SHA-1, zero-padded; checked
    /// out as an empty directory, like an uninitialised submodule.
    Gitlink = 0o160_000,
}

impl Mode {
    #[must_use]
    pub const fn bits(self) -> u32 {
        self as u32
    }

    /// The mode these git bits name; any other file mode git writes
    /// (644 with group write, say) is a plain file.
    /// # Errors
    /// Fails on bits that name no mode.
    pub fn from_bits(bits: u32) -> crate::Result<Self> {
        Ok(match bits {
            0o100_755 => Self::Exec,
            0o120_000 => Self::Symlink,
            0o040_000 => Self::Dir,
            0o160_000 => Self::Gitlink,
            b if b & 0o170_000 == 0o100_000 => Self::File,
            _ => return Err(crate::Error::Corrupt("unknown tree entry mode")),
        })
    }
}

impl core::fmt::Octal for Mode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Octal::fmt(&self.bits(), f)
    }
}
