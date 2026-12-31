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
    /// The boxes an edge gateway listed beside this one. They are paired
    /// with it by no code, so they take copies of sealed volumes only.
    #[serde(default)]
    pool: Vec<String>,
    /// It files the sealed volumes of other boxes apart from its own. A box
    /// with an older LosOS does not, and takes none.
    #[serde(default)]
    apart: bool,
}

impl About {
    /// Whether each of the two reaches the other, paired or not, so both
    /// can hold copies of one sealed volume.
    #[must_use]
    pub fn knows(&self, other: &Self) -> bool {
        self.apart && other.apart && self.reaches(&other.name) && other.reaches(&self.name)
    }

    /// Every other box this one reaches, the paired ones first.
    pub fn known(&self) -> impl Iterator<Item = &String> {
        let pool = self.pool.iter();
        let pool = pool.filter(|name| !self.peers.contains(name) && **name != self.name);
        self.peers.iter().chain(pool)
    }

    fn reaches(&self, name: &String) -> bool {
        self.peers.contains(name) || self.pool.contains(name)
    }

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
    with(record),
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
