//! Percent coding, for URLs and `data:` URIs.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

/// Percent coding of a URL's parts.
pub struct Percent;

impl Percent {
    /// Everything but RFC 3986's unreserved characters, encoded.
    #[must_use]
    pub fn encode(text: &str) -> String {
        text.bytes()
            .map(|b| {
                if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
                    char::from(b).to_string()
                } else {
                    format!("%{b:02X}")
                }
            })
            .collect()
    }

    /// The text without its escapes; what is not an escape stays as it is.
    #[must_use]
    pub fn decode(text: &str) -> String {
        let bytes = text.as_bytes();
        let mut out = Vec::with_capacity(bytes.len());
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'%' && i + 2 < bytes.len() {
                let escape = text.get(i + 1..i + 3);
                if let Some(b) = escape.and_then(|hex| u8::from_str_radix(hex, 16).ok()) {
                    out.push(b);
                    i += 3;
                    continue;
                }
            }
            out.push(bytes[i]);
            i += 1;
        }
        String::from_utf8_lossy(&out).into_owned()
    }
}
