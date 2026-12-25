//! SHA-256 and lowercase hex, the two forms the mesh writes digests in.

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write as _;

use sha2::{Digest as _, Sha256};

/// Bytes as lowercase hex, and back.
pub(crate) struct Hex;

impl Hex {
    pub(crate) fn encode(bytes: &[u8]) -> String {
        bytes.iter().fold(String::new(), |mut out, byte| {
            let _ = write!(out, "{byte:02x}");
            out
        })
    }

    pub(crate) fn decode(text: &str) -> Option<Vec<u8>> {
        (0..text.len())
            .step_by(2)
            .map(|at| u8::from_str_radix(text.get(at..at + 2)?, 16).ok())
            .collect()
    }

    /// The SHA-256 of `bytes`, in hex.
    pub(crate) fn sha256(bytes: &[u8]) -> String {
        Self::encode(&Sha256::digest(bytes))
    }
}
