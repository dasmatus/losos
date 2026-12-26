//! What travels in the two round trips.

use alloc::{collections::BTreeMap, format, string::String, vec::Vec};

use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{Deserialize, Serialize};

use super::Refusal;

/// `GET /passport?nonce=`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hello {
    /// The settings file's text, byte for byte.
    pub settings: String,
    /// The pin of the TLS key the gateway's front door presents
    /// ([`crate::gateway::pin`]), which the nonce signature covers.
    pub tls_key: String,
    /// The Ed25519 signature over [`Hello::nonce_message`], hex.
    pub nonce_signature: String,
    pub tpm: TpmIdentity,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TpmIdentity {
    /// `TPM2B_PUBLIC` of the endorsement key, hex.
    pub ek_public: String,
    /// The maker's certificate for it, DER in base64.
    pub ek_cert: String,
    /// Intermediate certificates, DER in base64, any order.
    #[serde(default)]
    pub ek_chain: Vec<String>,
    /// `TPM2B_PUBLIC` of the attestation key, hex.
    pub ak_public: String,
}

/// `POST /passport/attest`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttestRequest {
    pub nonce: String,
    /// The credential, in the file format `tpm2_activatecredential -i`
    /// reads, hex.
    pub credential: String,
}

/// The answer to [`AttestRequest`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttestAnswer {
    /// The credential's secret as the TPM opened it, hex.
    pub secret: String,
    /// `TPMS_ATTEST` of the quote, hex.
    pub attest: String,
    /// `TPMT_SIGNATURE` over it, hex.
    pub signature: String,
    /// The quoted PCRs' SHA-256 values, by index, hex.
    pub pcrs: BTreeMap<String, String>,
    /// The firmware's event log, base64.
    pub event_log: String,
}

/// One value of an answer: what it is called and its text.
pub(super) struct Field<'a>(pub(super) &'a str, pub(super) &'a str);

impl Field<'_> {
    pub(super) fn hex(&self) -> Result<Vec<u8>, Refusal> {
        hex::decode(self.1).map_err(|_| Refusal::malformed(format!("{} is not hex", self.0)))
    }

    pub(super) fn base64(&self) -> Result<Vec<u8>, Refusal> {
        STANDARD
            .decode(self.1)
            .map_err(|_| Refusal::malformed(format!("{} is not base64", self.0)))
    }
}
