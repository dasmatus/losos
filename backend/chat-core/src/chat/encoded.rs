//! Percent-encoding for the homeserver's addresses.

use alloc::string::String;
use core::fmt::Write as _;

/// Text put into an address.
pub trait Encoded {
    /// The text percent-encoded as one path segment or query value.
    fn encoded(&self) -> String;
}

impl Encoded for str {
    fn encoded(&self) -> String {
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
