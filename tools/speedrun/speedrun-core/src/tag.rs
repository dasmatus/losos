//! Annotated git tags, kept byte for byte.

use alloc::vec::Vec;

use crate::hash::ObjectId;

/// An annotated git tag: `target` is the speedrun id it points at,
/// `raw` the git tag's bytes after its `object` line, verbatim.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(raw), copy(target), new)]
pub struct Tag {
    target: ObjectId,
    raw: Vec<u8>,
}
