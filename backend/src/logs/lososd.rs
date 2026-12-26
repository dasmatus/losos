//! The log reader's question to lososd: who is this, and what do they see
//! in the sidebar (`GET /api/me`, `GET /api/pins`)? One HTTP/1.0 request
//! over loopback with short timeouts, because the answer that matters most
//! is "lososd does not answer", and the page must not wait long for it.

use losos_logs_core::Question;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

pub use losos_logs_core::Answer;

/// The most of an answer read.
const MAX_ANSWER: u64 = 1 << 20;

#[derive(Debug, Clone)]
pub struct Lososd {
    pub addr: SocketAddr,
    pub timeout: Duration,
}

impl Lososd {
    #[must_use]
    pub fn new(addr: SocketAddr) -> Lososd {
        Lososd {
            addr,
            timeout: Duration::from_secs(3),
        }
    }

    /// `GET path` with `headers`.
    #[must_use]
    pub fn get(&self, path: &str, headers: &[(&str, String)]) -> Answer {
        let Ok(mut stream) = TcpStream::connect_timeout(&self.addr, self.timeout) else {
            return Answer::Down;
        };
        let _ = stream.set_read_timeout(Some(self.timeout));
        let _ = stream.set_write_timeout(Some(self.timeout));
        let request = Question::get(path, headers);
        if stream.write_all(request.as_bytes()).is_err() {
            return Answer::Down;
        }
        let mut raw = Vec::new();
        if stream.take(MAX_ANSWER).read_to_end(&mut raw).is_err() {
            return Answer::Down;
        }
        Answer::read(&raw)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    #[test]
    fn nobody_listening_is_down() {
        let port = TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap();
        // The listener is gone by now.
        assert_eq!(Lososd::new(port).get("/api/me", &[]), Answer::Down);
    }

    #[test]
    fn headers_go_along_without_line_breaks() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            let mut buf = [0u8; 4096];
            let n = s.read(&mut buf).unwrap();
            s.write_all(b"HTTP/1.0 200 OK\r\n\r\n{\"name\":\"matus\"}")
                .unwrap();
            String::from_utf8_lossy(&buf[..n]).into_owned()
        });
        let answer = Lososd::new(addr).get(
            "/api/me",
            &[("Remote-User", "matus\r\nX-Losos-As: root".to_string())],
        );
        assert_eq!(answer, Answer::Json(serde_json::json!({"name": "matus"})));
        let request = server.join().unwrap();
        assert!(
            request.contains("Remote-User: matusX-Losos-As: root\r\n"),
            "{request}"
        );
        assert!(!request.contains("\nX-Losos-As"));
    }
}
