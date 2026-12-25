//! The box's public UUID: what names it to the market, which vouches for its
//! domains by it. It stays the same for the life of the installation.

// The box already has a UUID, the recovery code, but that is a credential
// and must not be handed to the edge. This one is a one-way function of the
// code: nothing in it gives the code away.

use alloc::format;
use alloc::string::String;

use sha2::{Digest as _, Sha256};

use crate::recovery::Code;

/// The box's identifier outside itself.
pub struct BoxId;

impl BoxId {
    /// The UUID derived from the box's recovery code. The prefix keeps it
    /// apart from every other digest of the same code.
    #[must_use]
    pub fn uuid(recovery_code: &str) -> String {
        let digest = Self::sha256(format!("losos-box-id-v1:{recovery_code}").as_bytes());
        let mut bytes = [0u8; 16];
        bytes.copy_from_slice(&digest[..16]);
        Code::from_bytes(bytes)
    }

    /// SHA-256 of `data`.
    #[must_use]
    pub fn sha256(data: &[u8]) -> [u8; 32] {
        Sha256::digest(data).into()
    }
}

#[cfg(test)]
mod tests;
