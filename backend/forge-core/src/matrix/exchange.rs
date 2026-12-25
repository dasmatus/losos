//! One `GET` to another server, and what came back.

use alloc::format;
use alloc::string::String;
use serde_json::Value;

/// Where a URL leads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Exchange<'a> {
    pub tls: bool,
    /// The host, with the port when the URL has one.
    pub authority: &'a str,
    pub host: &'a str,
    pub port: u16,
    pub path: &'a str,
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
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn query_values_are_encoded() {
        assert_eq!(Exchange::encode("a b/c+d"), "a%20b%2Fc%2Bd");
        assert_eq!(Exchange::encode("abc-_.~"), "abc-_.~");
    }

    #[test]
    fn a_url_says_where_to_connect_and_what_to_ask() {
        let to = Exchange::parse("https://box.local/.well-known/x?a=1").unwrap();
        assert_eq!((to.tls, to.host, to.port), (true, "box.local", 443));
        assert_eq!(
            to.request(),
            "GET /.well-known/x?a=1 HTTP/1.0\r\nHost: box.local\r\n\
             Accept: application/json\r\nUser-Agent: LosOS Repos\r\n\r\n"
        );
        let to = Exchange::parse("http://127.0.0.1:8448").unwrap();
        assert_eq!((to.tls, to.port, to.path), (false, 8448, "/"));
        assert_eq!(to.authority, "127.0.0.1:8448");
        assert_eq!(Exchange::parse("ftp://box.local/"), None);
        assert_eq!(Exchange::parse("https://box.local:x/"), None);
    }

    #[test]
    fn an_answer_is_a_status_and_json() {
        let read = |raw: &str| Exchange::answer(raw.as_bytes());
        assert_eq!(
            read("HTTP/1.1 200 OK\r\nA: b\r\n\r\n{\"sub\":\"x\"}\n"),
            Some((200, json!({"sub": "x"})))
        );
        assert_eq!(
            read("HTTP/1.1 404 No\r\n\r\n<html>"),
            Some((404, Value::Null))
        );
        assert_eq!(read("garbage"), None);
        assert_eq!(read("HTTP/1.1 ok\r\n\r\n{}"), None);
    }
}
