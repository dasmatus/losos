//! Minimal HTTP/1.1 client over TLS, for rqlite.

use super::access::RqliteAt;
use super::tls::Tls;
use anyhow::{anyhow, bail};
use std::fmt::Write as _;
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;
use url::Url;

#[derive(Clone, Copy)]
enum Timeout {
    Connect,
    Io,
}

impl Timeout {
    fn duration(self) -> Duration {
        match self {
            Self::Connect => Duration::from_secs(5),
            Self::Io => Duration::from_secs(15),
        }
    }
}

#[derive(losos_fields::Fields)]
#[fields(get)]
pub struct Reply {
    status: u16,
    body: Vec<u8>,
}

/// The minimal HTTP/1.1 client.
#[derive(Default)]
pub struct Http {
    tls: Tls,
}

impl Http {
    /// Send one request with `Connection: close` and parse the reply. The
    /// password goes out only once the node has shown its certificate.
    ///
    /// # Errors
    /// When the host cannot be reached, is not the node or answers nonsense.
    pub fn send(
        &self,
        access: &RqliteAt,
        method: &str,
        url: &Url,
        body: Option<&[u8]>,
    ) -> anyhow::Result<Reply> {
        let authorization = access.authorization()?;
        let host = url
            .host_str()
            .ok_or_else(|| anyhow!("rqlite URL has no host"))?;
        let port = url
            .port_or_known_default()
            .ok_or_else(|| anyhow!("rqlite URL has no port"))?;
        let address = (host, port)
            .to_socket_addrs()?
            .next()
            .ok_or_else(|| anyhow!("rqlite host {host} does not resolve"))?;
        let stream = TcpStream::connect_timeout(&address, Timeout::Connect.duration())?;
        stream.set_read_timeout(Some(Timeout::Io.duration()))?;
        stream.set_write_timeout(Some(Timeout::Io.duration()))?;
        let mut stream = self.tls.wrap(access, host, stream)?;
        let target = url.query().map_or_else(
            || url.path().to_owned(),
            |query| format!("{}?{query}", url.path()),
        );
        let mut head = format!(
            "{method} {target} HTTP/1.1\r\nHost: {host}:{port}\r\n\
             Authorization: {authorization}\r\nConnection: close\r\n"
        );
        if let Some(data) = body {
            head.push_str("Content-Type: application/json\r\n");
            let _ = write!(head, "Content-Length: {}\r\n", data.len());
        }
        head.push_str("\r\n");
        stream.write_all(head.as_bytes())?;
        if let Some(data) = body {
            stream.write_all(data)?;
        }
        stream.flush()?;
        let mut raw = Vec::new();
        stream.read_to_end(&mut raw)?;
        Self::parse(&raw)
    }

    fn parse(raw: &[u8]) -> anyhow::Result<Reply> {
        let split = raw
            .windows(4)
            .position(|window| window == b"\r\n\r\n")
            .ok_or_else(|| anyhow!("malformed HTTP reply"))?;
        let head = std::str::from_utf8(&raw[..split])?;
        let mut lines = head.split("\r\n");
        let status_line = lines
            .next()
            .ok_or_else(|| anyhow!("missing HTTP status line"))?;
        let status = status_line
            .split_whitespace()
            .nth(1)
            .ok_or_else(|| anyhow!("missing HTTP status"))?
            .parse::<u16>()?;
        let mut chunked = false;
        let mut length = None;
        for line in lines {
            let Some((name, value)) = line.split_once(':') else {
                continue;
            };
            let value = value.trim();
            if name.eq_ignore_ascii_case("transfer-encoding")
                && value.to_ascii_lowercase().contains("chunked")
            {
                chunked = true;
            } else if name.eq_ignore_ascii_case("content-length") {
                length = Some(value.parse::<usize>()?);
            }
        }
        let body = &raw[split + 4..];
        let body = if chunked {
            Self::dechunk(body)?
        } else if let Some(length) = length {
            body.get(..length)
                .ok_or_else(|| anyhow!("short HTTP body"))?
                .to_vec()
        } else {
            body.to_vec()
        };
        Ok(Reply { status, body })
    }

    fn dechunk(mut data: &[u8]) -> anyhow::Result<Vec<u8>> {
        let mut out = Vec::new();
        loop {
            let Some(line_end) = data.windows(2).position(|window| window == b"\r\n") else {
                bail!("malformed chunked body");
            };
            let line = std::str::from_utf8(&data[..line_end])?;
            let size_text = line.split(';').next().unwrap_or("").trim();
            let size = usize::from_str_radix(size_text, 16)?;
            data = &data[line_end + 2..];
            if size == 0 {
                break;
            }
            let chunk = data.get(..size).ok_or_else(|| anyhow!("short chunk"))?;
            out.extend_from_slice(chunk);
            data = data
                .get(size + 2..)
                .ok_or_else(|| anyhow!("missing chunk terminator"))?;
        }
        Ok(out)
    }
}
