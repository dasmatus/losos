//! Serde for an archive the edge sends as base64.

use base64::Engine as _;
use serde::{Deserialize, Deserializer};

/// Bytes that travel as a base64 string.
pub(super) struct Base64;

impl Base64 {
    pub(super) fn bytes<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<u8>, D::Error> {
        let s = String::deserialize(deserializer)?;
        base64::engine::general_purpose::STANDARD
            .decode(s.as_bytes())
            .map_err(serde::de::Error::custom)
    }
}
