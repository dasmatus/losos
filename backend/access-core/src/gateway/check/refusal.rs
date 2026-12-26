//! Why a gateway is not trusted.

use alloc::string::{String, ToString};

use crate::gateway::{ekcert::CertError, passport::PassportError, tpm::TpmError};

/// Why a gateway is not trusted.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Refusal {
    #[error("the gateway's answer is malformed: {0}")]
    Malformed(String),
    #[error("the passport does not hold: {0}")]
    Passport(PassportError),
    #[error("the passport is for {named}, not {asked}")]
    WrongUrl { named: String, asked: String },
    #[error("the nonce is not signed by the gateway's key")]
    NonceSignature,
    #[error("the fee settings differ from the ones this box ships: {0}")]
    Payout(String),
    #[error("this box ships no LosOS payout addresses, so no gateway can be checked")]
    NoPayouts,
    #[error("the TPM is not one this box knows: {0}")]
    UnknownTpm(String),
    #[error("the gateway runs an image this box has no measurements for")]
    UnknownImage,
    #[error("the firmware log has an entry in PCR 4 this box does not judge (kind {0:#x})")]
    UnknownBootEvent(u32),
    #[error("forged attestation: {0}")]
    Forged(&'static str),
    #[error("the gateway's settings or state changed after it booted (PCR 15)")]
    Tainted,
    #[error("the firmware started a program that is not part of the published image")]
    BootPath,
}

impl From<TpmError> for Refusal {
    /// What the TPM wrote does not read.
    fn from(error: TpmError) -> Refusal {
        Refusal::malformed(error)
    }
}

impl From<CertError> for Refusal {
    fn from(error: CertError) -> Refusal {
        Refusal::UnknownTpm(error.to_string())
    }
}

impl Refusal {
    pub(super) fn malformed(what: impl core::fmt::Display) -> Refusal {
        Refusal::Malformed(what.to_string())
    }

    /// Is this proof that someone changed the gateway? Then the box
    /// disables it for good. Everything else is a reason to wait.
    #[must_use]
    pub fn tampered(&self) -> bool {
        matches!(
            self,
            Refusal::Forged(_) | Refusal::Tainted | Refusal::BootPath
        )
    }

    /// A short name for the API and the UI.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Refusal::Malformed(_) => "malformed",
            Refusal::Passport(_) => "passport",
            Refusal::WrongUrl { .. } => "wrongUrl",
            Refusal::NonceSignature => "nonceSignature",
            Refusal::Payout(_) => "payoutChanged",
            Refusal::NoPayouts => "noPayouts",
            Refusal::UnknownTpm(_) => "unknownTpm",
            Refusal::UnknownImage => "unknownImage",
            Refusal::UnknownBootEvent(_) => "unknownBootEvent",
            Refusal::Forged(_) => "forged",
            Refusal::Tainted => "tainted",
            Refusal::BootPath => "bootPath",
        }
    }
}
