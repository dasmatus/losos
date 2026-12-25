//! The WebSocket to simplex-chat on loopback, and the environment.

use std::net::{SocketAddr, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use losos_secure_chat_core::{Error, Frame, Loopback, Transport};
use serde_json::Value;
use tokio_tungstenite::tungstenite;

use super::Bridge;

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
    addr: String,
    /// Calls made so far, for the next `corrId`.
    calls: AtomicU32,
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
}

impl Transport for WsTransport {
    fn call(&self, cmd: &str) -> Result<Value, Error> {
        let sock = Loopback::parse(&self.addr).ok_or(Error::NotLoopback)?;
        self.ask(sock, cmd).map_err(Broken::error)
    }
}

impl WsTransport {
    /// One command and its answer, over a socket of its own.
    fn ask(&self, sock: SocketAddr, cmd: &str) -> Result<Value, Broken> {
        let wait = Wait::SocketSeconds.duration();
        let stream = TcpStream::connect_timeout(&sock, wait)?;
        stream.set_read_timeout(Some(wait))?;
        stream.set_write_timeout(Some(wait))?;
        let url = format!("ws://{sock}");
        let (mut ws, _response) = tungstenite::client::client(url.as_str(), stream)
            .map_err(|_| Error::SimpleX("handshake".into()))?;
        let call = self.calls.fetch_add(1, Ordering::Relaxed);
        let frame = Frame::new(format!("losos-{}-{call}", std::process::id()));
        ws.send(tungstenite::Message::text(frame.request(cmd)?))?;
        loop {
            match ws.read()? {
                tungstenite::Message::Text(text) => {
                    if let Some(resp) = frame.answer(text.as_str())? {
                        let _ = ws.close(None);
                        return Ok(resp);
                    }
                }
                tungstenite::Message::Close(_) => {
                    return Err(Error::SimpleX("closed".into()).into())
                }
                _ => {}
            }
        }
    }
}

/// Why a call failed: an [`Error`], or trouble of the socket's that becomes
/// one naming its type.
enum Broken {
    Said(Error),
    Socket(tungstenite::Error),
}

impl Broken {
    fn error(self) -> Error {
        let kind = match self {
            Broken::Said(why) => return why,
            Broken::Socket(tungstenite::Error::Io(why)) => match why.kind() {
                std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock => "timeout",
                _ => "io",
            },
            Broken::Socket(
                tungstenite::Error::ConnectionClosed | tungstenite::Error::AlreadyClosed,
            ) => "closed",
            Broken::Socket(tungstenite::Error::Tls(_)) => "tls",
            Broken::Socket(tungstenite::Error::Capacity(_)) => "capacity",
            Broken::Socket(tungstenite::Error::Protocol(_)) => "protocol",
            Broken::Socket(tungstenite::Error::WriteBufferFull(_)) => "write-buffer-full",
            Broken::Socket(tungstenite::Error::Utf8(_)) => "utf8",
            Broken::Socket(tungstenite::Error::AttackAttempt) => "attack",
            Broken::Socket(tungstenite::Error::Url(_)) => "url",
            Broken::Socket(_) => "error",
        };
        Error::SimpleX(kind.into())
    }
}

impl From<Error> for Broken {
    fn from(why: Error) -> Broken {
        Broken::Said(why)
    }
}

impl From<std::io::Error> for Broken {
    fn from(why: std::io::Error) -> Broken {
        Broken::Socket(why.into())
    }
}

impl From<tungstenite::Error> for Broken {
    fn from(why: tungstenite::Error) -> Broken {
        Broken::Socket(why)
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
        if Loopback::parse(&addr).is_none() {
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
