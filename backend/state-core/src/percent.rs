//! Percent-encoding for a URL's query or path segment, byte by byte.

use alloc::string::String;
use core::fmt::Write as _;

/// Text that can be put into a URL as one query value or path segment.
pub trait PercentEncode {
    /// Every byte but letters, digits and `-_.~` as `%XX`.
    fn percent_encoded(&self) -> String;
}

impl PercentEncode for str {
    fn percent_encoded(&self) -> String {
        let mut out = String::with_capacity(self.len());
        for byte in self.bytes() {
            if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
                out.push(char::from(byte));
            } else {
                let _ = write!(out, "%{byte:02X}");
            }
        }
        out
    }
}

#[cfg(test)]
mod tests;
