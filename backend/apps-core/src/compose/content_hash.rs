//! Names for what a file holds.

use alloc::string::String;
use core::fmt::Write;
use sha2::{Digest, Sha256};

/// The SHA-256 of some bytes, as lowercase hex.
pub(super) struct ContentHash(String);

impl ContentHash {
    pub(super) fn of(bytes: &[u8]) -> Self {
        let digest = Sha256::digest(bytes);
        let mut hex = String::with_capacity(64);
        for byte in digest {
            // Writing to a string cannot fail.
            let _ = write!(hex, "{byte:02x}");
        }
        Self(hex)
    }

    pub(super) fn full(&self) -> &str {
        &self.0
    }

    /// The first 16 letters, which names on the box and in Swarm carry.
    pub(super) fn short(&self) -> &str {
        &self.0[..16]
    }
}

#[cfg(test)]
mod tests;
