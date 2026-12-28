//! Who a write is by, in version vectors and in the names of conflict
//! copies.

use alloc::format;
use alloc::string::String;

use losos_hivemind::hybrid::SignPublic;
use losos_hivemind::BoxNames;

/// A box's id in version vectors.
pub struct WriterId;

impl WriterId {
    /// The id from the box's signing key: two boxes that share a host name
    /// still write under different ids.
    #[must_use]
    pub fn of(public: &SignPublic) -> u64 {
        let mut key = public.ecdsa().clone();
        key.extend_from_slice(public.mldsa());
        let hash = blake3::derive_key("losos hivemind 2026-12 writer id", &key);
        let mut first = [0u8; 8];
        first.copy_from_slice(&hash[..8]);
        u64::from_le_bytes(first)
    }
}

/// A conflict copy names its writer by id; boxes of a shared folder each
/// write their own place in it, so the name is seldom read.
pub struct Writers;

impl BoxNames for Writers {
    fn name_of(&self, box_id: u64) -> String {
        format!("{box_id:016x}")
    }
}

#[cfg(test)]
mod tests;
