//! One `GET` to another server, and what came back.

use alloc::format;
use alloc::string::String;
use serde_json::Value;

/// Where a URL leads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(tls, host, port))]
pub struct Exchange<'a> {
    tls: bool,
    /// The host, with the port when the URL has one.
    authority: &'a str,
    host: &'a str,
    port: u16,
    path: &'a str,
}

impl<'a> Exchange<'a> {
    /// `None` for anything but an http(s) URL with a port that is one.
    #[must_use]
    pub fn parse(url: &'a str) -> Option<Exchange<'a>> {
        let (tls, rest) = match url.strip_prefix("https://") {
            Some(rest) => (true, rest),
            None => (false, url.strip_prefix("http://")?),
        };
        let (authority, path) = match rest.find('/') {
            Some(i) => (&rest[..i], &rest[i..]),
            None => (rest, "/"),
        };
        let (host, port) = match authority.rsplit_once(':') {
            Some((host, port)) => (host, port.parse::<u16>().ok()?),
            None => (authority, if tls { 443 } else { 80 }),
        };
        Some(Exchange {
            tls,
            authority,
            host,
            port,
            path,
        })
    }

    #[must_use]
    pub fn request(&self) -> String {
        let Exchange {
            authority, path, ..
        } = self;
        format!(
            "GET {path} HTTP/1.0\r\nHost: {authority}\r\nAccept: application/json\r\nUser-Agent: LosOS Repos\r\n\r\n"
        )
    }

    /// The most of an answer that is read, in bytes.
    #[must_use]
    pub fn most_read() -> usize {
        64 * 1024
    }

    /// The status and the body of an answer, `Null` when the body is no
    /// JSON. `None` when it is not HTTP.
    #[must_use]
    pub fn answer(raw: &[u8]) -> Option<(u16, Value)> {
        let text = String::from_utf8_lossy(raw);
        let (head, body) = text.split_once("\r\n\r\n")?;
        let status = head.split_whitespace().nth(1)?.parse::<u16>().ok()?;
        Some((
            status,
            serde_json::from_str(body.trim()).unwrap_or(Value::Null),
        ))
    }

    /// Percent-encoding for a query value.
    #[must_use]
    pub fn encode(text: &str) -> String {
        text.bytes()
            .map(|byte| match byte {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                    String::from(byte as char)
                }
                _ => format!("%{byte:02X}"),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;
