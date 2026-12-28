//! lososd's question to LosOS Login about a token (RFC 7662), over
//! loopback as the confidential client `lososd`.

use alloc::format;
use alloc::string::String;

use base64::Engine;

/// One question: the token, and the address the request came to. LosOS
/// Login checks that a token is asked about where it was issued.
#[derive(Debug, Clone, Copy)]
pub struct Introspection<'a> {
    token: &'a str,
    host: &'a str,
}

impl<'a> Introspection<'a> {
    /// The question, when `token` looks like one of LosOS Login's and
    /// `host` can go into a header; nothing else is ever asked.
    #[must_use]
    pub fn of(token: &'a str, host: &'a str) -> Option<Self> {
        (Self::is_login_token(token) && Self::valid_host(host)).then_some(Self { token, host })
    }

    /// Whether `token` looks like LosOS Login's access token (`losos_at_`, or
    /// Authelia's `authelia_at_` until they expire); nothing else is sent to it.
    #[must_use]
    pub fn is_login_token(token: &str) -> bool {
        (token.starts_with("losos_at_") || token.starts_with("authelia_at_"))
            && token.len() <= 512
            && token
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.'))
    }

    /// A host as nginx passes it: a name or an address, with a port perhaps.
    /// Anything else is not put in a header.
    fn valid_host(host: &str) -> bool {
        !host.is_empty()
            && host.len() <= 255
            && host.bytes().all(|byte| {
                byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b':' | b'[' | b']')
            })
    }

    /// What a remembered answer is filed under, before it is hashed.
    #[must_use]
    pub fn key(&self) -> String {
        format!("{}\n{}", self.host, self.token)
    }

    /// The whole HTTP request, with `lososd`'s client `secret`.
    #[must_use]
    pub fn request(&self, secret: &str) -> String {
        let basic = base64::engine::general_purpose::STANDARD.encode(format!("lososd:{secret}"));
        let host = self.host;
        // The token is letters, digits and `_-.` (checked in `of`): nothing
        // in it needs escaping in a form body.
        let body = format!("token={}&token_type_hint=access_token", self.token);
        format!(
            "POST /auth/api/oidc/introspection HTTP/1.1\r\nHost: {host}\r\n\
             X-Forwarded-Proto: https\r\nX-Forwarded-Host: {host}\r\n\
             Authorization: Basic {basic}\r\n\
             Content-Type: application/x-www-form-urlencoded\r\n\
             Accept: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
    }
}

#[cfg(test)]
mod tests;
