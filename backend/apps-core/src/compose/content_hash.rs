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
mod tests {
    use super::ContentHash;

    #[test]
    fn it_is_the_hash_sha256sum_prints() {
        let hash = ContentHash::of(b"one");
        let want = "7692c3ad3540bb803c020b3aee66cd8887123234ea0c6e7143c0add73ff431ed";
        assert_eq!(hash.full(), want);
        assert_eq!(hash.short(), "7692c3ad3540bb80");
    }
}
