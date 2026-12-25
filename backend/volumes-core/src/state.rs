//! What a box tells of itself and of the copies it holds.

use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use crate::block::Version;
use crate::record::Record;

/// A box as a place for copies.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, with(shares), build)]
pub struct About {
    name: String,
    peers: Vec<String>,
    shares: bool,
    free: u64,
    /// What its copies take on its disk, in bytes; an older box leaves it out.
    #[serde(default)]
    used: u64,
}

impl About {
    /// Whether each of the two is paired with the other, so both can hold
    /// copies of one volume.
    #[must_use]
    pub fn paired_with(&self, other: &Self) -> bool {
        self.peers.contains(&other.name) && other.peers.contains(&self.name)
    }
}

/// One copy as its box sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(
    get(record, epoch, promised, writer),
    copy(version),
    take(record, writer),
    build
)]
pub struct State {
    record: Record,
    version: Version,
    epoch: u32,
    /// The box that epoch was promised to.
    promised: String,
    /// The same box while its lease runs, and so the one writing.
    writer: Option<String>,
}
