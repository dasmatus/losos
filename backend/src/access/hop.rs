//! One HTTP call from this daemon to itself over loopback: who it goes as,
//! the request line and headers, and the answer read back.

use std::fmt::Write as _;
use std::io::{BufReader, Write};
use std::net::TcpStream;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};

use super::hop_answer::RawAnswer;

/// How long one inner call of [`Hop::send`] may take.
enum Limit {
    /// App search reaches out to the internet; everything else answers at
    /// once, a rebuild included (it answers a job).
    Seconds = 120,
}

/// Who a [`Hop::send`] call reaches and goes as: the daemon's port, the
/// admin token (none for a public route), the caller's address and the
/// person it acts for.
pub(crate) struct Hop<'a> {
    pub(crate) port: u16,
    pub(crate) admin_token: Option<&'a str>,
    pub(crate) remote: &'a str,
    pub(crate) person: Option<&'a str>,
    /// Headers of the caller's own request that say who they are, passed on.
    pub(crate) passed: &'a [(String, String)],
    /// A terminal's call: the inner request says so (`x-losos-terminal`).
    pub(crate) terminal: bool,
}

/// The request a [`Hop::send`] call makes.
pub(crate) struct RawCall<'a> {
    pub(crate) method: &'a str,
    pub(crate) path: &'a str,
    pub(crate) content_type: Option<&'a str>,
    pub(crate) payload: &'a [u8],
}

impl Hop<'_> {
    /// Whether a terminal token is kept from `path` whatever it asks
    /// through: a GraphQL field reaches no route its own call could not.
    pub(crate) fn kept_from_terminal(path: &str) -> bool {
        !losos_access::path_allowed(path, &super::ALLOWED, &super::FORBIDDEN)
    }

    /// [`super::forward`] with the body as bytes, and with no token at all for
    /// a caller who has none (a public route). A plugin's `dispatch.call` to one
    /// of this daemon's own routes goes this way (`crate::plugin`), so it is
    /// held to the same sign-in and section checks as a call from the page.
    pub(crate) fn send(&self, call: &RawCall<'_>) -> std::io::Result<RawAnswer> {
        let head = self.head(call)?;
        let mut stream = TcpStream::connect(("127.0.0.1", self.port))?;
        let timeout = Duration::from_secs(Limit::Seconds as u64);
        stream.set_read_timeout(Some(timeout))?;
        stream.set_write_timeout(Some(timeout))?;
        stream.write_all(head.as_bytes())?;
        stream.write_all(call.payload)?;
        stream.flush()?;
        RawAnswer::read(BufReader::new(stream))
    }

    /// [`Hop::send`] without holding a thread for as long as it takes, and
    /// given up after `patience`. A route's own `web::block` needs a thread of
    /// the same pool, so calls that each held one could leave it none.
    pub(crate) async fn send_within(
        &self,
        call: &RawCall<'_>,
        patience: Duration,
    ) -> std::io::Result<RawAnswer> {
        let head = self.head(call)?;
        let exchange = async {
            let mut stream = tokio::net::TcpStream::connect(("127.0.0.1", self.port)).await?;
            stream.write_all(head.as_bytes()).await?;
            stream.write_all(call.payload).await?;
            stream.flush().await?;
            let mut raw = Vec::new();
            let most = RawAnswer::most_on_the_wire();
            stream.take(most).read_to_end(&mut raw).await?;
            RawAnswer::read(raw.as_slice())
        };
        tokio::time::timeout(patience, exchange)
            .await
            .unwrap_or_else(|_| Err(std::io::ErrorKind::TimedOut.into()))
    }

    /// The request line and headers of `call`, up to its body.
    fn head(&self, call: &RawCall<'_>) -> std::io::Result<String> {
        let Hop {
            port,
            admin_token,
            remote,
            person,
            passed,
            terminal,
        } = *self;
        let RawCall {
            method,
            path,
            content_type,
            payload,
        } = *call;
        // The request line and every header below are written by hand: refuse
        // anything that could end a line.
        let clean = |v: &str| !v.bytes().any(|b| b == b'\r' || b == b'\n');
        if ![method, path, remote, content_type.unwrap_or("")]
            .iter()
            .all(|v| clean(v))
            || !passed
                .iter()
                .all(|(name, value)| clean(name) && clean(value))
            || !path.starts_with('/')
            || path.contains(' ')
        {
            return Err(RawAnswer::invalid(
                "a request line or header with a line break",
            ));
        }
        let mut head = format!(
            "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\
             X-Real-IP: {remote}\r\nConnection: close\r\nContent-Length: {}\r\n",
            payload.len()
        );
        if let Some(token) = admin_token {
            let _ = write!(head, "Authorization: Bearer {token}\r\n");
        }
        if let Some(content_type) = content_type {
            let _ = write!(head, "Content-Type: {content_type}\r\n");
        }
        if let Some(person) = person {
            // A sign-in name is lower-case letters, digits and `.-_`
            // (`crate::people::validate_name`), so it cannot break the header.
            if crate::people::validate_name(person).is_err() {
                return Err(RawAnswer::invalid("a token's owner is not a sign-in name"));
            }
            let _ = write!(head, "X-Losos-As: {person}\r\n");
        }
        for (name, value) in passed {
            let _ = write!(head, "{name}: {value}\r\n");
        }
        if terminal {
            head.push_str("X-Losos-Terminal: 1\r\n");
        }
        head.push_str("\r\n");
        Ok(head)
    }
}
