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
mod tests;
