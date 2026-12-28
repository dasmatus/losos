//! What the store keeps of a share, and the signature of a signed link.

use alloc::{format, string::String, vec::Vec};
use core::fmt::Write as _;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{Invalid, ShareMode, ShareRequest, StoreItem};

/// A share as the UI reads it. Mirrors the UI's `StoreShare`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get(token, url, repo_url, signature))]
pub struct StoreShare {
    token: String,
    mode: ShareMode,
    item: StoreItem,
    #[serde(skip_serializing_if = "Option::is_none")]
    url: Option<String>,
    #[serde(rename = "repoUrl", skip_serializing_if = "Option::is_none")]
    repo_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    signature: Option<String>,
    #[serde(rename = "createdAt")]
    created_at: String,
    #[serde(rename = "expiresAt", skip_serializing_if = "Option::is_none")]
    expires_at: Option<String>,
}

impl StoreShare {
    /// The share, unless its time is over by `passed`.
    ///
    /// # Errors
    /// The share has expired.
    pub fn unexpired(self, passed: impl Fn(&str) -> bool) -> Result<Self, Invalid> {
        if self.expires_at.as_deref().is_some_and(passed) {
            return Err(Invalid::new("this share has expired".into()));
        }
        Ok(self)
    }
}

/// A share about to be recorded.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(build)]
pub struct NewShare<'a> {
    /// Fresh from the system's random source: the token is the whole check.
    token: String,
    item: StoreItem,
    request: &'a ShareRequest,
    /// The time now, as RFC 3339.
    created_at: String,
}

impl NewShare<'_> {
    /// The record the store keeps of it.
    #[must_use]
    pub fn record(self) -> StoreShare {
        let signature = match self.request.mode() {
            ShareMode::Link => Some(self.signature()),
            ShareMode::Repos => None,
        };
        StoreShare {
            mode: self.request.mode(),
            item: self.item,
            url: signature
                .as_deref()
                .map(|signature| format!("/api/store/share/{}#{signature}", self.token)),
            repo_url: self.request.repo_url().clone(),
            signature,
            token: self.token,
            created_at: self.created_at,
            expires_at: self.request.expires_at().clone(),
        }
    }

    fn signature(&self) -> String {
        let material = serde_json::json!({
            "token": self.token,
            "item": {
                "id": self.item.id(),
                "kind": self.item.kind().as_str(),
                "name": self.item.name(),
                "installRef": self.item.install_ref(),
            },
            "expiresAt": self.request.expires_at().as_deref().unwrap_or(""),
        });
        let canonical = serde_json::to_vec(&material).unwrap_or_default();
        let mut signature = String::from("sha256:");
        for byte in Sha256::digest(&canonical) {
            let _ = write!(signature, "{byte:02x}");
        }
        signature
    }
}

/// Answer of `GET /api/store/shares`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get, new)]
pub struct StoreShareList {
    shares: Vec<StoreShare>,
    total: usize,
}
