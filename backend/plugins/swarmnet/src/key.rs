//! A box's data path key, which is also its data path address.

use alloc::string::String;
use base64::prelude::{Engine as _, BASE64_STANDARD};
use core::net::Ipv6Addr;
use sha2::{Digest, Sha256};

/// A `WireGuard` public key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Key([u8; 32]);

impl Key {
    /// The key in base64, as `wg` prints it.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let raw = BASE64_STANDARD.decode(text.trim()).ok()?;
        raw.try_into().ok().map(Self)
    }

    #[must_use]
    pub fn text(&self) -> String {
        BASE64_STANDARD.encode(self.0)
    }

    /// The one address this key may use: `fd` and the start of its SHA-256.
    /// Swarm tells every box the others' addresses, so a key a stranger
    /// hands out fits none of them (`modules/docker/swarm-link.nix`).
    #[must_use]
    pub fn address(&self) -> Ipv6Addr {
        let digest = Sha256::digest(self.0);
        let mut raw = [0xfd; 16];
        raw[1..].copy_from_slice(&digest[..15]);
        Ipv6Addr::from(raw)
    }
}
