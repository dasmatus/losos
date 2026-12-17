//! Annotated git tags, kept byte for byte.

use alloc::vec::Vec;

use crate::hash::ObjectId;

/// An annotated git tag: `target` is the speedrun id it points at,
/// `raw` the git tag's bytes after its `object` line, verbatim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tag {
    pub target: ObjectId,
    pub raw: Vec<u8>,
}
