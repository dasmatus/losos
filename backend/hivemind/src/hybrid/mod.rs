//! Hybrid post-quantum keys over aws-lc-rs: P-521 paired with ML-KEM-1024
//! for key exchange, ECDSA P-521 paired with ML-DSA-87 for signatures.
//! Each pair holds while either half holds; neither half is used alone.

#[cfg(feature = "aws")]
pub mod grant;
#[cfg(feature = "aws")]
pub mod kem;
pub mod keys;
#[cfg(feature = "aws")]
pub mod sign;
#[cfg(feature = "aws")]
pub mod wrap;

#[cfg(feature = "aws")]
pub use grant::{Grant, SessionLevel};
#[cfg(feature = "aws")]
pub use kem::KemSecret;
pub use keys::{HybridSignature, KemCiphertext, KemPublic, SignPublic};
#[cfg(feature = "aws")]
pub use sign::Signer;
#[cfg(feature = "aws")]
pub use wrap::KeyWrap;

/// Labels that keep each use of a derived secret apart.
#[cfg(feature = "aws")]
#[derive(Debug, Clone, Copy)]
pub(crate) enum Label {
    Kem,
    Signature,
    KeyWrap,
    SeedEcdsa,
    SeedMldsa,
}

#[cfg(feature = "aws")]
impl Label {
    pub(crate) fn text(self) -> &'static str {
        match self {
            Self::Kem => "losos hivemind 2026-12 hybrid kem p521 mlkem1024",
            Self::Signature => "losos hivemind 2026-12 hybrid signature p521 mldsa87",
            Self::KeyWrap => "losos hivemind 2026-12 person key wrap",
            Self::SeedEcdsa => "losos hivemind 2026-12 box seed to ecdsa p521",
            Self::SeedMldsa => "losos hivemind 2026-12 box seed to mldsa87",
        }
    }
}
