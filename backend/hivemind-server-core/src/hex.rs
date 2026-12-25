//! Hex text, for the control socket and the index's person ids.

use alloc::string::String;
use alloc::vec::Vec;

/// Lowercase hex to and from bytes.
pub struct Hex;

impl Hex {
    #[must_use]
    pub fn encode(bytes: &[u8]) -> String {
        bytes.iter().fold(String::new(), |mut out, b| {
            out.push(char::from(b"0123456789abcdef"[usize::from(b >> 4)]));
            out.push(char::from(b"0123456789abcdef"[usize::from(b & 15)]));
            out
        })
    }

    /// `None` unless `text` is an even run of hex digits.
    #[must_use]
    pub fn decode(text: &str) -> Option<Vec<u8>> {
        if !text.len().is_multiple_of(2) {
            return None;
        }
        (0..text.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(text.get(i..i + 2)?, 16).ok())
            .collect()
    }

    /// Exactly 32 bytes of hex, such as a person's key.
    #[must_use]
    pub fn key(text: &str) -> Option<[u8; 32]> {
        Self::decode(text)?.try_into().ok()
    }
}
