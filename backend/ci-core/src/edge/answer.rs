//! What comes back: an answer's status and body, out of curl's output or
//! off a socket.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// An answer of the edge or of a Unix socket.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    pub code: u16,
    pub body: Vec<u8>,
}

impl Answer {
    /// Out of what curl wrote with `--write-out "\n%{http_code}"`.
    /// # Errors
    /// When there is no status at the end.
    pub fn of_curl(mut raw: Vec<u8>) -> Result<Answer, String> {
        let cut = raw
            .iter()
            .rposition(|byte| *byte == b'\n')
            .ok_or("curl gave no status")?;
        let code = Self::number(Self::text(&raw[cut + 1..])?.trim())?;
        raw.truncate(cut);
        Ok(Answer { code, body: raw })
    }

    /// Out of a whole HTTP/1.0 answer.
    /// # Errors
    /// When its head is cut off or has no status.
    pub fn of_http(mut raw: Vec<u8>) -> Result<Answer, String> {
        let end = raw
            .windows(4)
            .position(|bytes| bytes == b"\r\n\r\n")
            .ok_or("no end of headers")?;
        let status = Self::text(&raw[..end])?.lines().next().unwrap_or_default();
        let code = Self::number(status.split_whitespace().nth(1).ok_or("no status")?)?;
        let body = raw.split_off(end + 4);
        Ok(Answer { code, body })
    }

    fn text(raw: &[u8]) -> Result<&str, String> {
        core::str::from_utf8(raw).map_err(|err| err.to_string())
    }

    fn number(text: &str) -> Result<u16, String> {
        text.parse()
            .map_err(|err: core::num::ParseIntError| err.to_string())
    }

    #[must_use]
    pub fn is_success(&self) -> bool {
        (200..300).contains(&self.code)
    }

    /// What the log says about a refusal by the edge, `to` a path or a
    /// claim: its status and the start of its words.
    #[must_use]
    pub fn refusal(&self, to: &str) -> String {
        let words = String::from_utf8_lossy(&self.body);
        let words: String = words.chars().take(300).collect();
        format!("the edge answered {} to {to}: {words}", self.code)
    }
}

#[cfg(test)]
mod tests {
    use super::Answer;
    use alloc::string::ToString;

    #[test]
    fn curl_writes_the_status_after_the_body() {
        let answer = Answer::of_curl(b"two\nlines\n503".to_vec()).unwrap();
        assert_eq!(
            (answer.code, answer.body.as_slice()),
            (503, &b"two\nlines"[..])
        );
        assert!(!answer.is_success());
        assert_eq!(Answer::of_curl(b"\n204".to_vec()).unwrap().body, b"");
        assert_eq!(
            Answer::of_curl(b"204".to_vec()).unwrap_err(),
            "curl gave no status"
        );
        assert!(Answer::of_curl(b"x\nabc".to_vec()).is_err());
        assert!(Answer::of_curl(b"x\n\xff".to_vec()).is_err());
    }

    #[test]
    fn a_socket_s_answer_has_a_head_and_a_body() {
        let raw = b"HTTP/1.1 200 OK\r\nA: b\r\n\r\nbody\r\n\r\nmore";
        let answer = Answer::of_http(raw.to_vec()).unwrap();
        assert_eq!(answer.code, 200);
        assert_eq!(answer.body, b"body\r\n\r\nmore");
        let refused = |raw: &[u8]| Answer::of_http(raw.to_vec()).unwrap_err();
        assert_eq!(refused(b"HTTP/1.1 200 OK\r\n"), "no end of headers");
        assert_eq!(refused(b"HTTP/1.1\r\n\r\n"), "no status");
        assert_eq!(refused(b"\r\n\r\n"), "no status");
        assert_eq!(
            refused(b"HTTP/1.1 many\r\n\r\n"),
            "invalid digit found in string"
        );
    }

    #[test]
    fn a_refusal_carries_the_start_of_the_edge_s_words() {
        let answer = Answer {
            code: 413,
            body: "\u{e9}".repeat(400).into_bytes(),
        };
        assert_eq!(
            answer.refusal("/ci/submit"),
            "the edge answered 413 to /ci/submit: ".to_string() + &"\u{e9}".repeat(300)
        );
    }
}
