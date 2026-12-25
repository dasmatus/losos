//! HTTP over a Unix socket.

use anyhow::Context as _;
use losos_ci_core::edge::Answer;
use losos_ci_core::edge::Head;
use std::io::{Read as _, Write as _};
use std::path::Path;
use std::time::Duration;

// ── LosOS Repos, over its internal socket ────────────────────────────────────

/// HTTP over a Unix socket.
pub(crate) struct Unix;

impl Unix {
    /// One HTTP/1.0 exchange over a Unix socket: the answer's status and body.
    pub(crate) fn unix_http(
        socket: &Path,
        method: &str,
        path: &str,
        content_type: Option<&str>,
        body: &[u8],
        max: u64,
        timeout: Duration,
    ) -> anyhow::Result<(u16, Vec<u8>)> {
        let headers: Vec<(&str, &str)> =
            content_type.map_or_default(|ct| vec![("Content-Type", ct)]);
        Self::unix_http_with(socket, method, path, &headers, body, max, timeout)
    }

    /// [`unix_http`] with headers of the caller's. Names and values must hold
    /// no line break; the callers pass fixed names and checked values.
    pub(crate) fn unix_http_with(
        socket: &Path,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        body: &[u8],
        max: u64,
        timeout: Duration,
    ) -> anyhow::Result<(u16, Vec<u8>)> {
        let head = Head::text(method, path, headers, body.len()).map_err(anyhow::Error::msg)?;
        let mut stream = std::os::unix::net::UnixStream::connect(socket)
            .with_context(|| format!("connecting to {}", socket.display()))?;
        stream.set_read_timeout(Some(timeout))?;
        stream.set_write_timeout(Some(timeout))?;
        stream.write_all(head.as_bytes())?;
        stream.write_all(body)?;
        let mut raw = Vec::new();
        (&mut stream).take(max + 64 * 1024).read_to_end(&mut raw)?;
        let (code, body) = Answer::of_http(raw)
            .map_err(anyhow::Error::msg)?
            .into_parts();
        if body.len() as u64 > max {
            return Err(std::io::Error::from(std::io::ErrorKind::FileTooLarge).into());
        }
        Ok((code, body))
    }
}
