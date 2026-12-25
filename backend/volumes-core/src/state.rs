//! What a box tells of itself and of the copies it holds.

use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use crate::block::Version;
use crate::record::Record;

/// A box as a place for copies.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct About {
    pub name: String,
    pub peers: Vec<String>,
    pub shares: bool,
    pub free: u64,
    /// What its copies take on its disk, in bytes; an older box leaves it out.
    #[serde(default)]
    pub used: u64,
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
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    pub record: Record,
    pub version: Version,
    pub epoch: u32,
    /// The box that epoch was promised to.
    pub promised: String,
    /// The same box while its lease runs, and so the one writing.
    pub writer: Option<String>,
}
