//! What the browser sends back from `navigator.credentials`: the
//! credential's id and the authenticator's answer, binary parts as
//! base64url text, the shape `PublicKeyCredential.toJSON()` gives.

use alloc::string::String;
use alloc::vec::Vec;
use base64::Engine;
use serde::Deserialize;

/// base64url, read with or without padding.
pub struct Base64Url;

impl Base64Url {
    #[must_use]
    pub fn encode(bytes: &[u8]) -> String {
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
    }

    #[must_use]
    pub fn decode(text: &str) -> Option<Vec<u8>> {
        base64::engine::general_purpose::URL_SAFE_NO_PAD
            .decode(text.trim_end_matches('='))
            .ok()
    }
}

/// A credential with the answer `Reply` of one ceremony.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Credential<Reply> {
    pub id: String,
    #[serde(default)]
    pub raw_id: Option<String>,
    #[serde(rename = "type")]
    pub kind: String,
    pub response: Reply,
}

impl<Reply> Credential<Reply> {
    /// The credential id, when `id` and `rawId` agree and it is a passkey.
    #[must_use]
    pub fn key_id(&self) -> Option<Vec<u8>> {
        let id = Base64Url::decode(&self.id)?;
        let agrees = self
            .raw_id
            .as_deref()
            .is_none_or(|raw| Base64Url::decode(raw).as_deref() == Some(id.as_slice()));
        (agrees && self.kind == "public-key" && !id.is_empty()).then_some(id)
    }
}

/// The answer to `navigator.credentials.create`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Attestation {
    #[serde(rename = "clientDataJSON")]
    pub client_data_json: String,
    pub attestation_object: String,
}

/// The answer to `navigator.credentials.get`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssertionReply {
    #[serde(rename = "clientDataJSON")]
    pub client_data_json: String,
    pub authenticator_data: String,
    pub signature: String,
    #[serde(default)]
    pub user_handle: Option<String>,
}
