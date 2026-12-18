//! The box's credential store, as this daemon sees it.
//!
//! Every secret the box keeps is a systemd credential: one file per secret
//! in `/etc/credstore.encrypted`, encrypted by `systemd-creds` to the TPM, or
//! to the host key on a box without one. `modules/credentials.nix` declares
//! them, makes the box's own on first boot (or adopts the plaintext file an
//! older box kept) and hands each to the services that read it with
//! `LoadCredentialEncrypted=`.
//!
//! The store itself (the registry, the list, a new value, sealing one a
//! person gives) is `losos-credentials` (losos-project/common). What stays
//! here is where this box keeps the registry and the random source new
//! values come from.

use std::path::PathBuf;

pub use losos_credentials::{
    Credentials, Entropy, Entry, Error, FakeSeal, Format, Key, Limit, Refused, Registry, Seal,
    Status, SystemdCreds,
};

/// Where the registry is when `$LOSOS_CREDENTIALS_FILE` is unset.
pub const DEFAULT_REGISTRY: &str = "/etc/losos/credentials.json";

/// The system random source, through ring as everywhere else in lososd.
pub struct Ring;

impl Entropy for Ring {
    fn fill(&self, bytes: &mut [u8]) -> std::io::Result<()> {
        use ring::rand::SecureRandom as _;
        ring::rand::SystemRandom::new()
            .fill(bytes)
            .map_err(|_| std::io::Error::other("the system random source failed"))
    }
}

/// The box's store: the registry from `$LOSOS_CREDENTIALS_FILE` or
/// [`DEFAULT_REGISTRY`], sealed by `systemd-creds`.
pub fn from_env() -> Credentials {
    let registry = std::env::var("LOSOS_CREDENTIALS_FILE")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .map_or_else(|| PathBuf::from(DEFAULT_REGISTRY), PathBuf::from);
    Credentials::new(registry, Box::new(SystemdCreds), Box::new(Ring))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_fills_every_byte_and_twice_differently() {
        let (mut a, mut b) = ([0u8; 64], [0u8; 64]);
        Ring.fill(&mut a).unwrap();
        Ring.fill(&mut b).unwrap();
        assert_ne!(a, b);
        let value = Format::Hex32.make(&Ring).unwrap();
        assert_eq!(value.len(), 64);
        assert!(value.iter().all(u8::is_ascii_hexdigit));
    }
}
