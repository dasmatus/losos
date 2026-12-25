//! What a git client's headers say about how it speaks.

use alloc::string::{String, ToString};

/// The `Git-Protocol` and `Content-Encoding` headers.
pub struct Protocol;

impl Protocol {
    /// Whether the client asked for protocol version 2.
    #[must_use]
    pub fn wants_v2(protocol: Option<&str>) -> bool {
        protocol.is_some_and(|asked| asked.split(':').any(|pair| pair.trim() == "version=2"))
    }

    /// A `Git-Protocol` value safe to hand git in its environment: what
    /// clients send is `key=value` pairs joined by colons.
    #[must_use]
    pub fn clean(value: &str) -> Option<String> {
        let ok = !value.is_empty()
            && value.len() < 256
            && value
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '=' | ':' | '.' | '-' | '_'));
        ok.then(|| value.to_string())
    }

    /// Whether a `Content-Encoding` says the body is gzipped.
    #[must_use]
    pub fn is_gzip(encoding: &str) -> bool {
        encoding.eq_ignore_ascii_case("gzip") || encoding.eq_ignore_ascii_case("x-gzip")
    }
}

#[cfg(test)]
mod tests;
