//! What lososd said, read out of the bytes it sent.

use alloc::string::String;
use serde_json::Value;

/// What lososd said.
#[derive(Debug, Clone, PartialEq)]
pub enum Answer {
    /// 200 with a JSON body.
    Json(Value),
    /// Any other answer.
    Status(u16),
    /// No answer: not listening, too slow, or not HTTP.
    Down,
}

impl Answer {
    /// The most of an answer read, in bytes. JSON cut short there does not
    /// parse and reads as a status.
    #[must_use]
    pub const fn max_len() -> u64 {
        1 << 20
    }

    /// An HTTP/1.x answer.
    #[must_use]
    pub fn read(raw: &[u8]) -> Self {
        let Some(split) = raw.windows(4).position(|bytes| bytes == b"\r\n\r\n") else {
            return Self::Down;
        };
        let head = String::from_utf8_lossy(&raw[..split]);
        let Some(status) = head
            .lines()
            .next()
            .filter(|line| line.starts_with("HTTP/1."))
            .and_then(|line| line.split_whitespace().nth(1))
            .and_then(|code| code.parse::<u16>().ok())
        else {
            return Self::Down;
        };
        if status != 200 {
            return Self::Status(status);
        }
        serde_json::from_slice(&raw[split + 4..]).map_or(Self::Status(status), Self::Json)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_are_read() {
        assert_eq!(
            Answer::read(b"HTTP/1.0 200 OK\r\ncontent-type: application/json\r\n\r\n{\"a\":1}"),
            Answer::Json(serde_json::json!({"a": 1}))
        );
        assert_eq!(
            Answer::read(b"HTTP/1.1 401 Unauthorized\r\n\r\n"),
            Answer::Status(401)
        );
        assert_eq!(Answer::read(b"garbage"), Answer::Down);
    }

    #[test]
    fn json_cut_short_is_only_a_status() {
        let cut = b"HTTP/1.0 200 OK\r\n\r\n{\"a\":";
        assert_eq!(Answer::read(cut), Answer::Status(200));
    }

    #[test]
    fn what_is_not_an_http_1_status_line_is_no_answer() {
        assert_eq!(Answer::read(b"SSH-2.0-x 200\r\n\r\n{}"), Answer::Down);
        assert_eq!(Answer::read(b"HTTP/1.0 fine\r\n\r\n{}"), Answer::Down);
        assert_eq!(Answer::read(b""), Answer::Down);
    }
}
