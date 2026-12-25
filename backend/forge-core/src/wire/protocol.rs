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
mod tests {
    use super::*;

    #[test]
    fn protocol_v2_is_seen_and_odd_values_dropped() {
        assert!(Protocol::wants_v2(Some("version=2")));
        assert!(Protocol::wants_v2(Some("object-format=sha1:version=2")));
        assert!(!Protocol::wants_v2(Some("version=1")));
        assert!(!Protocol::wants_v2(None));
        assert_eq!(Protocol::clean("version=2").as_deref(), Some("version=2"));
        assert_eq!(Protocol::clean("version=2\nX=1"), None);
        assert_eq!(Protocol::clean("$(reboot)"), None);
        assert_eq!(Protocol::clean(""), None);
    }

    #[test]
    fn a_gzipped_body_is_known_by_either_name() {
        assert!(Protocol::is_gzip("gzip"));
        assert!(Protocol::is_gzip("X-GZIP"));
        assert!(!Protocol::is_gzip("br"));
    }
}
