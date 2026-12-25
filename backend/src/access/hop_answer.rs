//! An HTTP/1.1 answer read back from this daemon's own port.

use std::io::{BufRead, Read};

use super::Inner;

/// The caps on one answer.
enum Limit {
    /// The largest one passed back.
    Bytes = 8 << 20,
    /// What its status line, headers and chunk sizes may add to it.
    Framing = 1 << 20,
}

/// What [`Hop::send`] got back: the status, the content type and the
/// body as bytes.
#[derive(losos_fields::Fields)]
#[fields(get, edit(body), take(body), build)]
pub(crate) struct RawAnswer {
    status: u16,
    content_type: Option<String>,
    body: Vec<u8>,
}

impl RawAnswer {
    /// Parse an HTTP/1.1 answer: status, headers, then a body by length, by
    /// chunks, or to the end of the stream.
    pub(super) fn read(mut reader: impl BufRead) -> std::io::Result<RawAnswer> {
        let mut line = String::new();
        reader.read_line(&mut line)?;
        let status: u16 = line
            .split_whitespace()
            .nth(1)
            .and_then(|s| s.parse().ok())
            .ok_or_else(|| RawAnswer::invalid("no status line"))?;
        let mut length: Option<u64> = None;
        let mut content_type: Option<String> = None;
        let mut chunked = false;
        loop {
            line.clear();
            if reader.read_line(&mut line)? == 0 {
                return Err(RawAnswer::invalid("the headers ended early"));
            }
            let header = line.trim_end();
            if header.is_empty() {
                break;
            }
            if let Some((name, value)) = header.split_once(':') {
                let value = value.trim();
                if name.eq_ignore_ascii_case("content-type") {
                    content_type = Some(value.to_string());
                } else if name.eq_ignore_ascii_case("content-length") {
                    length = value.parse().ok();
                } else if name.eq_ignore_ascii_case("transfer-encoding")
                    && value.eq_ignore_ascii_case("chunked")
                {
                    chunked = true;
                }
            }
        }
        let mut bytes = Vec::new();
        if chunked {
            loop {
                line.clear();
                reader.read_line(&mut line)?;
                let size = u64::from_str_radix(line.trim().split(';').next().unwrap_or(""), 16)
                    .map_err(|_| RawAnswer::invalid("a chunk size"))?;
                if size == 0 {
                    break;
                }
                if bytes.len() as u64 + size > Limit::Bytes as u64 {
                    return Err(RawAnswer::invalid("the answer is too large"));
                }
                let mut chunk =
                    vec![0u8; usize::try_from(size).map_err(|_| RawAnswer::invalid("size"))?];
                reader.read_exact(&mut chunk)?;
                bytes.extend_from_slice(&chunk);
                line.clear();
                reader.read_line(&mut line)?;
            }
        } else {
            // One byte over the cap tells a full answer from a cut one.
            let limit = length.unwrap_or(u64::MAX).min(Limit::Bytes as u64 + 1);
            reader.take(limit).read_to_end(&mut bytes)?;
            if bytes.len() as u64 > Limit::Bytes as u64 {
                return Err(RawAnswer::invalid("the answer is too large"));
            }
            if length.is_some_and(|told| told > bytes.len() as u64) {
                return Err(RawAnswer::invalid("the answer ended early"));
            }
        }
        Ok(RawAnswer {
            status,
            content_type,
            body: bytes,
        })
    }

    /// The bytes that hold any answer [`RawAnswer::read`] takes, and one too
    /// large for it as well.
    pub(super) fn most_on_the_wire() -> u64 {
        Limit::Bytes as u64 + Limit::Framing as u64
    }

    pub(super) fn invalid(what: &str) -> std::io::Error {
        std::io::Error::new(std::io::ErrorKind::InvalidData, what.to_string())
    }

    /// The body as JSON, else as a string of its text, else null when empty.
    pub(crate) fn json_or_text(&self) -> serde_json::Value {
        if self.body.is_empty() {
            return serde_json::Value::Null;
        }
        serde_json::from_slice(&self.body).unwrap_or_else(|_| {
            serde_json::Value::String(String::from_utf8_lossy(&self.body).into_owned())
        })
    }
}

impl Inner {
    /// [`RawAnswer::read`] with the body as JSON.
    pub(crate) fn read(reader: impl BufRead) -> std::io::Result<Inner> {
        let raw = RawAnswer::read(reader)?;
        Ok(Inner {
            status: raw.status,
            body: raw.json_or_text(),
        })
    }
}
