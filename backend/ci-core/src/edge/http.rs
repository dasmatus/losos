//! The head of an HTTP/1.0 request over a Unix socket.

use alloc::format;
use alloc::string::String;
use core::fmt::Write as _;

/// A request's line and headers. HTTP/1.0, so the server closes the
/// connection at the end of the body and there is no chunking to undo.
pub struct Head;

impl Head {
    /// The head of `method path` with a body of `length` bytes. Names and
    /// values come from the caller, so one with a line break is refused.
    /// # Errors
    /// When a header holds a line break.
    pub fn text(
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        length: usize,
    ) -> Result<String, &'static str> {
        let mut head =
            format!("{method} {path} HTTP/1.0\r\nHost: localhost\r\nContent-Length: {length}\r\n");
        for (name, value) in headers {
            if name.contains(['\r', '\n']) || value.contains(['\r', '\n']) {
                return Err("a header holds a line break");
            }
            let _ = write!(head, "{name}: {value}\r\n");
        }
        head.push_str("\r\n");
        Ok(head)
    }
}
