//! Docker's API over its socket, as far as reading a list goes.

use serde_json::Value;
use std::io::{self, Read as _, Write as _};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::Duration;

pub(crate) struct Docker {
    pub(crate) socket: PathBuf,
}

impl Docker {
    /// One GET. HTTP/1.0, so the answer ends where the connection does.
    pub(crate) fn get(&self, path: &str) -> io::Result<Value> {
        let mut stream = UnixStream::connect(&self.socket)?;
        stream.set_read_timeout(Some(Duration::from_secs(10)))?;
        stream.set_write_timeout(Some(Duration::from_secs(10)))?;
        write!(stream, "GET {path} HTTP/1.0\r\nHost: docker\r\n\r\n")?;
        let mut answer = Vec::new();
        stream.take(16 << 20).read_to_end(&mut answer)?;
        Self::body(&answer)
    }

    fn body(answer: &[u8]) -> io::Result<Value> {
        let blank = answer.windows(4).position(|four| four == b"\r\n\r\n");
        let (head, body) =
            answer.split_at(blank.ok_or_else(|| io::Error::other("Docker's answer has no head"))?);
        let head = String::from_utf8_lossy(head);
        let status = head.lines().next().unwrap_or_default();
        if status.split(' ').nth(1) != Some("200") {
            return Err(io::Error::other(format!("Docker answered {status}")));
        }
        Ok(serde_json::from_slice(&body[4..])?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_the_body_of_a_good_answer_only() {
        let good = Docker::body(b"HTTP/1.0 200 OK\r\nContent-Type: application/json\r\n\r\n[1]");
        assert_eq!(good.unwrap(), serde_json::json!([1]));
        assert!(Docker::body(b"HTTP/1.0 503 Service Unavailable\r\n\r\n{}").is_err());
        assert!(Docker::body(b"HTTP/1.0 200 OK\r\n").is_err());
    }
}
