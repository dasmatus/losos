//! The browser's own account of a ceremony (`clientDataJSON`): which kind,
//! the challenge, and the page that asked. Checked before anything else.

use super::party::Party;
use super::wire::Base64Url;
use alloc::string::String;
use alloc::vec::Vec;
use serde::Deserialize;

/// The two ceremonies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ceremony {
    /// Making a passkey.
    Create,
    /// Signing with one.
    Get,
}

impl Ceremony {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Create => "webauthn.create",
            Self::Get => "webauthn.get",
        }
    }
}

#[derive(Debug, Deserialize)]
struct Raw {
    #[serde(rename = "type")]
    kind: String,
    challenge: String,
    origin: String,
    #[serde(default, rename = "crossOrigin")]
    cross_origin: bool,
}

/// The checks.
pub struct ClientData;

impl ClientData {
    /// The challenge in `json`, when it is a `ceremony` from a page of
    /// `party`, not inside a frame of another site.
    #[must_use]
    pub fn challenge(json: &[u8], ceremony: Ceremony, party: &Party) -> Option<Vec<u8>> {
        let raw: Raw = serde_json::from_slice(json).ok()?;
        let fits = raw.kind == ceremony.as_str() && party.allows(&raw.origin) && !raw.cross_origin;
        if !fits {
            return None;
        }
        Base64Url::decode(&raw.challenge).filter(|c| !c.is_empty())
    }
}
