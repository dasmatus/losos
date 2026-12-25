//! The typed payloads [`crate::store::Objects::read`] hands back.

use alloc::vec::Vec;

use crate::hash::ObjectId;
use crate::object::{Commit, Object, TreeEntry};

/// An object kind's payload, read by [`Objects::read`].
pub trait Payload: Sized {
    /// The kind's name, for errors.
    fn kind() -> &'static str;
    fn from_object(object: Object) -> Option<Self>;
}

/// A blob's chunk list.
#[derive(losos_fields::Fields)]
#[fields(names(chunks), get, take)]
pub struct BlobChunks(Vec<ObjectId>);

/// A chunk's bytes.
#[derive(losos_fields::Fields)]
#[fields(names(bytes), get)]
pub struct ChunkBytes(Vec<u8>);

impl Payload for BlobChunks {
    fn kind() -> &'static str {
        "blob"
    }
    fn from_object(object: Object) -> Option<Self> {
        match object {
            Object::Blob(chunks) => Some(Self(chunks)),
            _ => None,
        }
    }
}

impl Payload for ChunkBytes {
    fn kind() -> &'static str {
        "chunk"
    }
    fn from_object(object: Object) -> Option<Self> {
        match object {
            Object::Chunk(bytes) => Some(Self(bytes)),
            _ => None,
        }
    }
}

impl Payload for Vec<TreeEntry> {
    fn kind() -> &'static str {
        "tree"
    }
    fn from_object(object: Object) -> Option<Self> {
        match object {
            Object::Tree(entries) => Some(entries),
            _ => None,
        }
    }
}

impl Payload for Commit {
    fn kind() -> &'static str {
        "commit"
    }
    fn from_object(object: Object) -> Option<Self> {
        match object {
            Object::Commit(c) => Some(c),
            _ => None,
        }
    }
}
