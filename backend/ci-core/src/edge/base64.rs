//! Bytes that travel as base64: a commit's archive, an artifact.

use alloc::string::String;
use alloc::vec::Vec;
use base64::engine::general_purpose::STANDARD;
use base64::{DecodeError, Engine as _};
use serde::{Deserialize, Deserializer};

/// Bytes that travel as a base64 string.
pub struct Base64;

impl Base64 {
    #[must_use]
    pub fn encode(data: &[u8]) -> String {
        STANDARD.encode(data)
    }

    /// # Errors
    /// When `text` is not base64.
    pub fn decode(text: &str) -> Result<Vec<u8>, DecodeError> {
        STANDARD.decode(text.as_bytes())
    }

    /// Serde for a field the edge sends as base64.
    /// # Errors
    /// When the field is not a string or not base64.
    pub fn bytes<'de, Source: Deserializer<'de>>(
        deserializer: Source,
    ) -> Result<Vec<u8>, Source::Error> {
        Self::decode(&String::deserialize(deserializer)?).map_err(serde::de::Error::custom)
    }
}
