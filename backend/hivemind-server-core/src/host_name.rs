//! The names a box's certificate may be held under.

use alloc::string::{String, ToString};

use losos_hivemind::Error;

/// A DNS name as a folder may carry it: lowercase labels of letters,
/// digits and inner hyphens, at least two of them.
pub struct HostName;

impl HostName {
    /// # Errors
    /// [`Error::Malformed`] for anything but such a name.
    pub fn check(raw: &[u8]) -> Result<String, Error> {
        let text = core::str::from_utf8(raw).map_err(|_| Error::Malformed)?;
        let label = |part: &str| {
            (1..=63).contains(&part.len())
                && !part.starts_with('-')
                && !part.ends_with('-')
                && part
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        };
        if text.len() > 253 || !text.contains('.') || !text.split('.').all(label) {
            return Err(Error::Malformed);
        }
        Ok(text.to_string())
    }
}
