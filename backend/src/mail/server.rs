//! Where the mail server is, and one HTTP exchange with it.

use std::io::{Read, Write};
use std::path::PathBuf;
use std::time::Duration;

use losos_mail_core::{Limit, Refused, Request, Response, Transport};

/// What the daemon needs to reach the mail server, from the environment
/// `modules/daemon.nix` sets.
#[derive(Debug, Clone, PartialEq, losos_fields::Fields)]
#[fields(get, build)]
pub struct Config {
    /// `127.0.0.1:<port>`, Stalwart's HTTP listener.
    addr: String,
    /// The administrator's secret, shared with the server.
    secret_file: PathBuf,
    /// The domain addresses are made in.
    domain: String,
}

impl Config {
    /// `$LOSOS_MAIL_ADDR`, `$LOSOS_MAIL_SECRET_FILE` and
    /// `$LOSOS_MAIL_DOMAIN`, which `modules/mail.nix` sets only while mail
    /// is live; `None` otherwise.
    pub(crate) fn from_env() -> Option<Config> {
        let var = |name: &str| std::env::var(name).ok().filter(|v| !v.trim().is_empty());
        Some(Config {
            addr: var("LOSOS_MAIL_ADDR")?,
            secret_file: PathBuf::from(var("LOSOS_MAIL_SECRET_FILE")?),
            domain: var("LOSOS_MAIL_DOMAIN")?.trim().to_ascii_lowercase(),
        })
    }
}

/// HTTP/1.0 over a TCP connection to the server's loopback listener. One
/// connection per request, read to the end: no chunked bodies, no keep
/// alive, nothing to get wrong.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub struct Loopback {
    addr: String,
}

impl Transport for Loopback {
    fn send(&self, req: &Request) -> Result<Response, Refused> {
        use std::net::{TcpStream, ToSocketAddrs};
        let to = self
            .addr
            .to_socket_addrs()
            .ok()
            .and_then(|mut a| a.next())
            .ok_or_else(Refused::not_up)?;
        let mut stream = TcpStream::connect_timeout(&to, Duration::from_secs(3))
            .map_err(|_| Refused::not_up())?;
        let _ = stream.set_read_timeout(Some(Duration::from_secs(30)));
        let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));
        stream
            .write_all(&req.to_bytes(&self.addr))
            .map_err(|_| Refused::not_up())?;
        let mut raw = Vec::new();
        (&mut stream)
            .take(Limit::Answer.value() as u64)
            .read_to_end(&mut raw)
            .map_err(|_| Refused::not_up())?;
        Response::parse(&raw).ok_or_else(|| Refused::odd("not HTTP"))
    }
}
