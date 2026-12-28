//! A box's key as the edge and the Hive section name it.

use alloc::string::String;

use crate::hex::Hex;

/// A box's key as the edge knows it: hex of the BLAKE3 hash of its
/// encoded hybrid public key, the same on both ends of a pairing.
pub struct Fingerprint;

impl Fingerprint {
    #[must_use]
    pub fn of(public: &[u8]) -> String {
        Hex::encode(blake3::hash(public).as_bytes())
    }
}
