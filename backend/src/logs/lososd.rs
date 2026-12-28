//! The log reader's question to lososd: who is this, and what do they see
//! in the sidebar (`GET /api/me`, `GET /api/pins`)? One HTTP/1.0 request
//! over loopback with short timeouts, because the answer that matters most
//! is "lososd does not answer", and the page must not wait long for it.

use losos_logs_core::Question;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

pub use losos_logs_core::Answer;

#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(with(timeout))]
pub struct Lososd {
    addr: SocketAddr,
    timeout: Duration,
}

impl Lososd {
    #[must_use]
    pub fn new(addr: SocketAddr) -> Lososd {
        Lososd {
            addr,
            timeout: Question::step_within(),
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
        if stream
            .take(Answer::max_len())
            .read_to_end(&mut raw)
            .is_err()
        {
            return Answer::Down;
        }
        Answer::read(&raw)
    }
}

#[cfg(test)]
mod tests;
