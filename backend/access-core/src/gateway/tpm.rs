//! The TPM 2.0 structures a box reads from a gateway, and the one it writes:
//! the TPM's own wire format (big-endian, sized buffers), parsed by hand. The
//! box never talks to a TPM. It reads what the gateway's TPM produced, and
//! makes the one input that TPM has to decrypt ([`Credential`]).

mod attest;
mod credential;
mod ids;
mod pcr;
mod public;
mod reader;
mod signature;

pub use attest::Attest;
pub use credential::Credential;
pub use ids::{Algorithm, Curve, KeyAttribute, Tag};
pub use pcr::Pcr;
pub use public::{Key, Public};
pub use signature::QuoteSignature;

/// Why the TPM's bytes do not hold.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TpmError {
    #[error("not a TPM structure: {0}")]
    Malformed(&'static str),
    #[error("unsupported: {0}")]
    Unsupported(&'static str),
    #[error("{0}")]
    Crypto(&'static str),
}

#[cfg(test)]
mod tests;
