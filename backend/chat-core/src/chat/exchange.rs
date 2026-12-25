//! One HTTP/1.0 exchange with a server on loopback: the request written
//! out, and the answer (never chunked, to 1.0) taken apart.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt::Write as _;

use serde_json::Value;

use super::{Asked, ChatError, Reply};

/// An answer taken apart: its status, its headers and the body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exchange {
    status: u16,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

/// Why LosOS Login's answer names no person.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nobody {
    /// It turned the request away, with this status.
    TurnedAway(u16),
    /// It let the request through, with this status, and named nobody.
    Unnamed(u16),
}

impl Exchange {
    /// The answer whose first line says `status`; `None` when its headers
    /// never end.
    #[must_use]
    pub fn read(status: u16, raw: &[u8]) -> Option<Self> {
        let at = raw.windows(4).position(|part| part == b"\r\n\r\n")?;
        let headers = String::from_utf8_lossy(&raw[..at])
            .lines()
            .skip(1)
            .filter_map(|line| line.split_once(':'))
            .map(|(key, value)| (key.trim().to_string(), value.trim().to_string()))
            .collect();
        Some(Self {
            status,
            headers,
            body: raw[at + 4..].to_vec(),
        })
    }

    /// The homeserver's answer, its body read as JSON.
    #[must_use]
    pub fn into_reply(self) -> Reply {
        Reply::build()
            .status(self.status)
            .headers(self.headers)
            .body(serde_json::from_slice(&self.body).unwrap_or(Value::Null))
            .done()
    }

    /// The person LosOS Login's answer names, with their groups.
    ///
    /// # Errors
    /// When it names nobody.
    pub fn person(self) -> Result<(String, Vec<String>), Nobody> {
        if !(200..300).contains(&self.status) {
            return Err(Nobody::TurnedAway(self.status));
        }
        let reply = Reply::build()
            .status(self.status)
            .headers(self.headers)
            .body(Value::Null)
            .done();
        let name = reply.header("remote-user").filter(|name| !name.is_empty());
        let name = name.ok_or(Nobody::Unnamed(self.status))?;
        let groups = reply
            .header("remote-groups")
            .unwrap_or("")
            .split(',')
            .map(|group| group.trim().to_string())
            .filter(|group| !group.is_empty())
            .collect();
        Ok((name.to_string(), groups))
    }

    /// One call of the homeserver's client API at `host`, written out.
    ///
    /// # Errors
    /// When the path or the token would break the request.
    pub fn call(
        host: &str,
        (method, path): (&str, &str),
        token: &str,
        body: Option<&Value>,
    ) -> Result<String, ChatError> {
        if !Self::header_safe(path) || !Self::header_safe(token) || path.contains(' ') {
            return Err(ChatError::NotForYou(
                "not a request lososd sends".to_string(),
            ));
        }
        let body = body.map_or_default(Value::to_string);
        let mut request = format!(
            "{method} {path} HTTP/1.0\r\nHost: {host}\r\nAccept: application/json\r\nContent-Length: {}\r\n",
            body.len()
        );
        if !token.is_empty() {
            let _ = write!(request, "Authorization: Bearer {token}\r\n");
        }
        if !body.is_empty() {
            request.push_str("Content-Type: application/json\r\n");
        }
        request.push_str("\r\n");
        request.push_str(&body);
        Ok(request)
    }

    /// The question nginx asks LosOS Login before every `/api/` request,
    /// about `asked`; `None` when a part of it would break the request.
    #[must_use]
    pub fn question(host: &str, asked: &Asked) -> Option<String> {
        let cookie = asked.cookie().as_deref().unwrap_or("");
        let (url, method) = (asked.original_url(), asked.original_method());
        let from = asked.forwarded_for();
        if ![cookie, url, method, from]
            .into_iter()
            .all(Self::header_safe)
        {
            return None;
        }
        Some(format!(
            "GET /auth/api/authz/auth-request HTTP/1.0\r\nHost: {host}\r\nCookie: {cookie}\r\n\
             X-Original-URL: {url}\r\nX-Original-Method: {method}\r\nX-Forwarded-For: {from}\r\n\r\n",
        ))
    }

    /// Whether a header's value cannot break the request it goes into.
    fn header_safe(value: &str) -> bool {
        !value
            .bytes()
            .any(|byte| byte == b'\r' || byte == b'\n' || byte == 0)
    }
}

#[cfg(test)]
mod tests;
