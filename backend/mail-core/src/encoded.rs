//! Header text outside ASCII.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

use base64::{engine::general_purpose::STANDARD, Engine as _};

/// A header value as RFC 2047 encoded words when it is not plain ASCII.
pub struct Encoded;

impl Encoded {
    #[must_use]
    pub fn words(text: &str) -> String {
        if text.chars().all(|c| c.is_ascii() && !c.is_ascii_control()) {
            return text.to_string();
        }
        // At most 45 bytes per word, whole characters only: 60 characters of
        // base64 plus the markers stays under the 75 a word may have.
        let mut words = Vec::new();
        let mut chunk = String::new();
        for c in text.chars().filter(|c| !c.is_control()) {
            if chunk.len() + c.len_utf8() > 45 {
                words.push(core::mem::take(&mut chunk));
            }
            chunk.push(c);
        }
        if !chunk.is_empty() {
            words.push(chunk);
        }
        words
            .iter()
            .map(|w| format!("=?UTF-8?B?{}?=", STANDARD.encode(w)))
            .collect::<Vec<_>>()
            .join("\r\n ")
    }
}
