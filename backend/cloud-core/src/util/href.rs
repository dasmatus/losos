//! Paths as they stand in an `href`.

use alloc::borrow::Cow;
use alloc::string::{String, ToString};
use percent_encoding::{percent_decode_str, utf8_percent_encode, NON_ALPHANUMERIC};

/// A path in an address.
pub struct Href;

impl Href {
    /// Percent-encode a path for an `href`, segment by segment, `/` kept.
    #[must_use]
    pub fn encode(path: &str) -> String {
        let kept = const {
            &NON_ALPHANUMERIC
                .remove(b'-')
                .remove(b'_')
                .remove(b'.')
                .remove(b'~')
                .remove(b'/')
        };
        utf8_percent_encode(path, kept).to_string()
    }

    /// The path an `href` holds; `None` when it is not UTF-8.
    #[must_use]
    pub fn decode(path: &str) -> Option<String> {
        percent_decode_str(path)
            .decode_utf8()
            .ok()
            .map(Cow::into_owned)
    }

    /// A form value, with what is not UTF-8 replaced.
    #[must_use]
    pub fn decode_lossy(value: &str) -> String {
        percent_decode_str(value).decode_utf8_lossy().into_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_round_trip_through_hrefs() {
        let path = "Photos/Holiday 2026/čaj & co.jpg";
        let encoded = Href::encode(path);
        assert!(!encoded.contains(' '));
        assert!(encoded.contains('/'));
        assert_eq!(Href::decode(&encoded).unwrap(), path);
        assert_eq!(Href::encode("a-b_c.d~e/f+g"), "a-b_c.d~e/f%2Bg");
        assert_eq!(Href::decode("%ff"), None);
    }
}
