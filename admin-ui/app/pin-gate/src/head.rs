//! The first lines a web view sends its proxy: `CONNECT host:port` for
//! HTTPS and web sockets over TLS, or a plain request with the whole
//! `http://` address in it.

use std::io;

use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};

/// Where the web view wants to go.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Target {
    /// A tunnel, for TLS.
    Connect { host: String, port: u16 },
    /// A plain HTTP request, its head rewritten for the origin server.
    Plain {
        host: String,
        port: u16,
        head: Vec<u8>,
    },
}

pub(crate) struct Head;

impl Head {
    /// Read the head (up to the blank line, at most 16 KiB) and say where
    /// it goes. The reader keeps whatever followed it.
    pub(crate) async fn read<R: AsyncRead + Unpin>(
        reader: &mut BufReader<R>,
    ) -> io::Result<Target> {
        let mut lines: Vec<String> = Vec::new();
        let mut taken = 0usize;
        loop {
            let mut line = Vec::new();
            let read = reader.read_until(b'\n', &mut line).await?;
            taken += read;
            if read == 0 || taken > 16 * 1024 {
                return Err(Head::bad("the request head is cut short or too long"));
            }
            let text = String::from_utf8(line).map_err(|_| Head::bad("not text"))?;
            let text = text.trim_end_matches(['\r', '\n']).to_string();
            if text.is_empty() {
                break;
            }
            lines.push(text);
        }
        Head::target(&lines)
    }

    pub(crate) fn target(lines: &[String]) -> io::Result<Target> {
        let first = lines.first().ok_or_else(|| Head::bad("no request line"))?;
        let mut words = first.split(' ');
        let (Some(method), Some(address), Some(version)) =
            (words.next(), words.next(), words.next())
        else {
            return Err(Head::bad("not a request line"));
        };
        if method.eq_ignore_ascii_case("CONNECT") {
            let (host, port) = Head::authority(address, 443)?;
            return Ok(Target::Connect { host, port });
        }
        let rest = address
            .strip_prefix("http://")
            .ok_or_else(|| Head::bad("only http:// goes through in the clear"))?;
        let (authority, path) = rest.find('/').map_or((rest, "/"), |at| rest.split_at(at));
        let (host, port) = Head::authority(authority, 80)?;
        let mut head = format!("{method} {path} {version}\r\n");
        for line in &lines[1..] {
            let name = line.split(':').next().unwrap_or_default().trim();
            if !name.eq_ignore_ascii_case("proxy-connection") {
                head.push_str(line);
                head.push_str("\r\n");
            }
        }
        head.push_str("\r\n");
        Ok(Target::Plain {
            host,
            port,
            head: head.into_bytes(),
        })
    }

    /// `host:port`, `[v6]:port` or a bare host, with `default` as its port.
    fn authority(text: &str, default: u16) -> io::Result<(String, u16)> {
        let (host, port) = match text.rsplit_once(':') {
            Some((host, port))
                if !port.contains(']') && (!host.contains(':') || host.ends_with(']')) =>
            {
                (host, port.parse().map_err(|_| Head::bad("not a port"))?)
            }
            _ => (text, default),
        };
        let host = host.trim_start_matches('[').trim_end_matches(']');
        if host.is_empty() {
            return Err(Head::bad("no host"));
        }
        Ok((host.to_string(), port))
    }

    fn bad(why: &str) -> io::Error {
        io::Error::new(io::ErrorKind::InvalidData, why.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &str) -> Vec<String> {
        text.split("\r\n").map(str::to_string).collect()
    }

    #[test]
    fn a_tunnel_names_its_host_and_port() {
        let target = Head::target(&lines(
            "CONNECT box.local:443 HTTP/1.1\r\nHost: box.local:443",
        ))
        .unwrap();
        assert_eq!(
            target,
            Target::Connect {
                host: "box.local".into(),
                port: 443
            }
        );
        let target = Head::target(&lines("CONNECT [fd00::1]:8443 HTTP/1.1")).unwrap();
        assert_eq!(
            target,
            Target::Connect {
                host: "fd00::1".into(),
                port: 8443
            }
        );
    }

    #[test]
    fn a_plain_request_loses_the_address_and_the_proxy_header() {
        let target = Head::target(&lines(
            "GET http://box.local/api/health HTTP/1.1\r\nHost: box.local\r\nProxy-Connection: keep-alive",
        ))
        .unwrap();
        let Target::Plain { host, port, head } = target else {
            panic!("not plain")
        };
        assert_eq!((host.as_str(), port), ("box.local", 80));
        assert_eq!(
            head,
            b"GET /api/health HTTP/1.1\r\nHost: box.local\r\n\r\n".to_vec()
        );
    }

    #[test]
    fn anything_else_is_refused() {
        assert!(Head::target(&lines("GET /relative HTTP/1.1")).is_err());
        assert!(Head::target(&lines("GET ftp://box/ HTTP/1.1")).is_err());
        assert!(Head::target(&lines("CONNECT :443 HTTP/1.1")).is_err());
    }
}
