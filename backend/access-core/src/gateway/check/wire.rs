//! What travels in the two round trips.

use alloc::{collections::BTreeMap, format, string::String, vec::Vec};

use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{Deserialize, Serialize};

use super::Refusal;

/// `GET /passport?nonce=`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, set(settings, tls_key), edit(settings), build)]
pub struct Hello {
    /// The settings file's text, byte for byte.
    settings: String,
    /// The pin of the TLS key the gateway's front door presents
    /// ([`crate::gateway::pin`]), which the nonce signature covers.
    tls_key: String,
    /// The Ed25519 signature over [`Hello::nonce_message`], hex.
    nonce_signature: String,
    tpm: TpmIdentity,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, build)]
pub struct TpmIdentity {
    /// `TPM2B_PUBLIC` of the endorsement key, hex.
    ek_public: String,
    /// The maker's certificate for it, DER in base64.
    ek_cert: String,
    /// Intermediate certificates, DER in base64, any order.
    #[serde(default)]
    ek_chain: Vec<String>,
    /// `TPM2B_PUBLIC` of the attestation key, hex.
    ak_public: String,
}

/// `POST /passport/attest`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, new)]
pub struct AttestRequest {
    nonce: String,
    /// The credential, in the file format `tpm2_activatecredential -i`
    /// reads, hex.
    credential: String,
}

/// The answer to [`AttestRequest`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, set(secret, attest, event_log), edit(pcrs), build)]
pub struct AttestAnswer {
    /// The credential's secret as the TPM opened it, hex.
    secret: String,
    /// `TPMS_ATTEST` of the quote, hex.
    attest: String,
    /// `TPMT_SIGNATURE` over it, hex.
    signature: String,
    /// The quoted PCRs' SHA-256 values, by index, hex.
    pcrs: BTreeMap<String, String>,
    /// The firmware's event log, base64.
    event_log: String,
}

/// One value of an answer: what it is called and its text.
#[derive(losos_fields::Fields)]
#[fields(names(value0, value1), new)]
pub(super) struct Field<'a>(&'a str, &'a str);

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
