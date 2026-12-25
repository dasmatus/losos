//! The box's public UUID.
//!
//! The appliance already has one UUID — the recovery code — but that is a
//! credential (see `recovery.rs`), so it must not be handed to the edge.
//! What is shared instead is a *derived* identifier: a one-way function of the
//! code, formatted as a UUID. It is stable for the life of the installation,
//! identifies this box to the market, which vouches for its domains by it,
//! and reveals nothing from which the code could be recovered.

use crate::recovery::Code;

/// Domain separation: the same code hashed for any other purpose gives a
/// different digest.
const DOMAIN: &str = "losos-box-id-v1:";

/// SHA-256 of `data`.
#[must_use]
pub fn sha256(data: &[u8]) -> [u8; 32] {
    let mut out = [0u8; 32];
    out.copy_from_slice(ring::digest::digest(&ring::digest::SHA256, data).as_ref());
    out
}

/// The UUID this box is known by outside it, derived from its recovery code.
#[must_use]
pub fn box_uuid(recovery_code: &str) -> String {
    let digest = sha256(format!("{DOMAIN}{recovery_code}").as_bytes());
    let mut bytes = [0u8; 16];
    bytes.copy_from_slice(&digest[..16]);
    Code::from_bytes(bytes)
}

#[cfg(test)]
mod tests;
