//! What is in a file, as the hashes of its blocks. A file that changed a
//! little is sent as the blocks that did, and the digest over the hashes
//! says whether what came out at the other end is the same.

use alloc::vec::Vec;

use sha2::{Digest as _, Sha256};

/// The hashes of a file's blocks, each [`crate::Limit::Block`] long.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Content(Vec<[u8; 32]>);

impl Content {
    /// Whether the block at `index` has this hash.
    #[must_use]
    pub fn has(&self, index: usize, hash: &[u8; 32]) -> bool {
        self.0.get(index) == Some(hash)
    }

    /// One digest for the whole file.
    #[must_use]
    pub fn digest(&self) -> [u8; 32] {
        let mut whole = Sha256::new();
        for hash in &self.0 {
            whole.update(hash);
        }
        whole.finalize().into()
    }
}

/// A file being read from its start, block by block.
#[derive(Debug, Default)]
pub struct Reading(Content);

impl Reading {
    /// Take the next block. Every one but the last is a whole block.
    pub fn block(&mut self, bytes: &[u8]) -> [u8; 32] {
        let hash = Sha256::digest(bytes).into();
        self.0 .0.push(hash);
        hash
    }

    /// How many blocks there were.
    #[must_use]
    pub fn blocks(&self) -> usize {
        self.0 .0.len()
    }

    /// The end of the file.
    #[must_use]
    pub fn end(self) -> Content {
        self.0
    }
}
