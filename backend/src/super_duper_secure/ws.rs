//! The WebSocket to simplex-chat on loopback, and the environment.

use std::net::{SocketAddr, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use serde_json::{json, Value};
use tokio_tungstenite::tungstenite;

use super::{Bridge, Error, Transport};

/// How long a socket step may take before the call gives up.
#[derive(Debug, Clone, Copy)]
#[repr(u8)]
pub enum Wait {
    /// Connecting, reading or writing, in seconds.
    SocketSeconds = 30,
}

impl Wait {
    /// The wait as a duration.
    #[must_use]
    pub fn duration(self) -> Duration {
        Duration::from_secs(u64::from(self as u8))
    }
}

/// Commands to simplex-chat on loopback, one WebSocket per call.
/// Frames whose `corrId` is not ours are skipped; nothing is logged.
pub struct WsTransport {
    pub addr: String,
    /// Calls made so far, for the next `corrId`.
    pub(super) calls: AtomicU32,
}

impl WsTransport {
    /// A transport to `addr`; [`Transport::call`] refuses non-loopback.
    #[must_use]
    pub fn new(addr: String) -> WsTransport {
        WsTransport {
            addr,
            calls: AtomicU32::new(0),
        }
    }

    /// `host:port` or `ws://host:port` on loopback; `None` otherwise.
    pub(super) fn loopback(addr: &str) -> Option<SocketAddr> {
        let trimmed = addr.trim();
        let authority = trimmed.strip_prefix("ws://").unwrap_or(trimmed);
        let sock: SocketAddr = authority.parse().ok()?;
        sock.ip().is_loopback().then_some(sock)
    }
}

impl Transport for WsTransport {
    fn call(&self, cmd: &str) -> Result<Value, Error> {
        let sock = WsTransport::loopback(&self.addr).ok_or(Error::NotLoopback)?;
        let wait = Wait::SocketSeconds.duration();
        let stream = TcpStream::connect_timeout(&sock, wait)?;
        stream.set_read_timeout(Some(wait))?;
        stream.set_write_timeout(Some(wait))?;
        let url = format!("ws://{sock}");
        let (mut ws, _response) = tungstenite::client::client(url.as_str(), stream)
            .map_err(|_| Error::SimpleX("handshake".into()))?;
        let call = self.calls.fetch_add(1, Ordering::Relaxed);
        let corr_id = format!("losos-{}-{call}", std::process::id());
        let request = json!({ "corrId": corr_id, "cmd": cmd });
        let text = serde_json::to_string(&request).map_err(|_| Error::SimpleX("json".into()))?;
        ws.send(tungstenite::Message::text(text))?;
        loop {
            match ws.read()? {
                tungstenite::Message::Text(text) => {
                    let Ok(frame) = serde_json::from_str::<Value>(text.as_str()) else {
                        return Err(Error::SimpleX("invalid frame".into()));
                    };
                    if frame.get("corrId").and_then(Value::as_str) != Some(corr_id.as_str()) {
                        continue;
                    }
                    let resp = frame.get("resp").cloned();
                    let resp = resp.ok_or_else(|| Error::SimpleX("no resp in answer".into()))?;
                    let _ = ws.close(None);
                    return Ok(resp);
                }
                tungstenite::Message::Close(_) => return Err(Error::SimpleX("closed".into())),
                _ => {}
            }
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Error {
        let timed_out = matches!(
            e.kind(),
            std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
        );
        Error::SimpleX(if timed_out { "timeout" } else { "io" }.into())
    }
}

impl From<tungstenite::Error> for Error {
    fn from(e: tungstenite::Error) -> Error {
        let error_type = match e {
            tungstenite::Error::Io(io) => return Error::from(io),
            tungstenite::Error::ConnectionClosed | tungstenite::Error::AlreadyClosed => "closed",
            tungstenite::Error::Tls(_) => "tls",
            tungstenite::Error::Capacity(_) => "capacity",
            tungstenite::Error::Protocol(_) => "protocol",
            tungstenite::Error::WriteBufferFull(_) => "write-buffer-full",
            tungstenite::Error::Utf8(_) => "utf8",
            tungstenite::Error::AttackAttempt => "attack",
            tungstenite::Error::Url(_) => "url",
            _ => "error",
        };
        Error::SimpleX(error_type.into())
    }
}

impl Bridge<WsTransport> {
    /// The bridge the module's environment names; `None` when the
    /// mode is off or `LOSOS_SUPER_DUPER_SECURE_API` is not loopback.
    #[must_use]
    pub fn from_env() -> Option<Bridge<WsTransport>> {
        let addr = std::env::var("LOSOS_SUPER_DUPER_SECURE_API").ok()?;
        let addr = addr.trim().to_string();
        if addr.is_empty() {
            return None;
        }
        if WsTransport::loopback(&addr).is_none() {
            tracing::warn!(
                "LOSOS_SUPER_DUPER_SECURE_API is not loopback; super duper secure messaging is off"
            );
            return None;
        }
        let Some(users_file) = std::env::var_os("LOSOS_SUPER_DUPER_SECURE_USERS_FILE")
            .filter(|path| !path.is_empty())
            .map(PathBuf::from)
        else {
            tracing::warn!("LOSOS_SUPER_DUPER_SECURE_USERS_FILE is not set; super duper secure messaging is off");
            return None;
        };
        Some(Bridge::new(WsTransport::new(addr), users_file))
    }
}
