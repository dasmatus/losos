//! What is asked of the caller's cryptography library: checking a
//! passkey's signature, and stretching a client's secret. lososd answers
//! with ring, which has no build without an operating system.

use core::num::NonZeroU32;

pub use losos_people_core::random::{NoRandom, Random};

/// The signature algorithms a passkey may use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PublicKey<'k> {
    /// ECDSA on P-256 with SHA-256: the uncompressed point.
    Es256(&'k [u8]),
    /// Ed25519: the 32-byte key.
    EdDsa(&'k [u8]),
    /// RSA PKCS#1 v1.5 with SHA-256, 2048 to 8192 bits.
    Rs256 {
        modulus: &'k [u8],
        exponent: &'k [u8],
    },
}

/// Checks public-key signatures.
pub trait Signatures {
    /// Whether `signature` over `message` was made by `key`.
    fn verifies(&self, key: PublicKey<'_>, message: &[u8], signature: &[u8]) -> bool;
}

/// A PBKDF2 hash as it is kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, take(rounds), build)]
pub struct Stretched<'h> {
    /// HMAC-SHA-512, else HMAC-SHA-256.
    wide: bool,
    rounds: NonZeroU32,
    salt: &'h [u8],
    hash: &'h [u8],
}

/// Checks secrets kept stretched.
pub trait Stretching {
    /// Whether `secret` stretches to `kept`, compared in constant time.
    fn matches(&self, kept: Stretched<'_>, secret: &[u8]) -> bool;
}
