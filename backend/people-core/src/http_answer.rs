//! Reading a whole HTTP/1.x answer from a loopback service.

use alloc::string::String;

/// An answer's status and body.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(new)]
pub struct HttpAnswer {
    status: u16,
    body: String,
}

impl HttpAnswer {
    /// Split `raw` into its status and its body.
    #[must_use]
    pub fn read(raw: &[u8]) -> Option<HttpAnswer> {
        let status = Self::status_of(raw)?;
        let head = raw.windows(4).position(|end| end == b"\r\n\r\n")?;
        let body = String::from_utf8_lossy(&raw[head + 4..]).into_owned();
        Some(HttpAnswer { status, body })
    }

    /// The status code on the first line of `raw`, if it has one.
    #[must_use]
    pub fn status_of(raw: &[u8]) -> Option<u16> {
        let line = raw.split(|byte| *byte == b'\n').next()?;
        let line = core::str::from_utf8(line).ok()?.trim_end_matches('\r');
        let mut parts = line.splitn(3, ' ');
        if !parts.next()?.starts_with("HTTP/1.") {
            return None;
        }
        parts.next()?.parse().ok()
    }
}
