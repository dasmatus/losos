//! Percent-encoding for a URL's query or path segment, byte by byte.

/// Text that can be put into a URL as one query value or path segment.
use std::fmt::Write as _;
pub trait PercentEncode {
    /// Every byte but letters, digits and `-_.~` as `%XX`.
    fn percent_encoded(&self) -> String;
}

impl PercentEncode for str {
    fn percent_encoded(&self) -> String {
        let mut out = String::with_capacity(self.len());
        for b in self.bytes() {
            if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
                out.push(char::from(b));
            } else {
                let _ = write!(out, "%{b:02X}");
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::PercentEncode;

    #[test]
    fn every_byte_outside_the_unreserved_set_is_encoded() {
        assert_eq!("nextcloud".percent_encoded(), "nextcloud");
        assert_eq!("a b&c=d".percent_encoded(), "a%20b%26c%3Dd");
        assert_eq!("-_.~".percent_encoded(), "-_.~");
        assert_eq!("é".percent_encoded(), "%C3%A9");
    }
}
