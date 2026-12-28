//! LosOS Cloud's answer, taken apart: the status and the body.

use alloc::{string::String, vec::Vec};

/// An HTTP/1.x answer read to the end of its socket.
#[derive(Debug, Clone, Copy)]
pub struct CloudAnswer;

impl CloudAnswer {
    /// The status and the body, undoing `Transfer-Encoding: chunked` when the
    /// server used it. `None` when it is not HTTP.
    #[must_use]
    pub fn split(raw: &[u8]) -> Option<(u16, Vec<u8>)> {
        let status = Self::status(raw)?;
        let end = raw.windows(4).position(|four| four == b"\r\n\r\n")?;
        let head = String::from_utf8_lossy(&raw[..end]).to_ascii_lowercase();
        let body = &raw[end + 4..];
        let chunked = head
            .lines()
            .any(|line| line.starts_with("transfer-encoding:") && line.contains("chunked"));
        let body = if chunked {
            Self::dechunk(body)?
        } else {
            body.to_vec()
        };
        Some((status, body))
    }

    /// The number in the status line.
    pub(super) fn status(raw: &[u8]) -> Option<u16> {
        let line = raw.split(|byte| *byte == b'\n').next()?;
        let line = core::str::from_utf8(line).ok()?.trim_end_matches('\r');
        let mut parts = line.splitn(3, ' ');
        if !parts.next()?.starts_with("HTTP/1.") {
            return None;
        }
        parts.next()?.parse().ok()
    }

    fn dechunk(mut body: &[u8]) -> Option<Vec<u8>> {
        let mut out = Vec::new();
        loop {
            let line_end = body.windows(2).position(|pair| pair == b"\r\n")?;
            let size_text = core::str::from_utf8(&body[..line_end]).ok()?;
            let size = usize::from_str_radix(size_text.split(';').next()?.trim(), 16).ok()?;
            body = &body[line_end + 2..];
            if size == 0 {
                return Some(out);
            }
            out.extend_from_slice(body.get(..size)?);
            body = body.get(size + 2..)?;
        }
    }
}
