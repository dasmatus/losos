//! How far the person of a browser's session got at signing in.

use std::io::{BufReader, Write};
use std::net::TcpStream;
use std::time::Duration;

use losos_sign_in_core::cookie::Cookie;
use losos_sign_in_core::rules::Level;

use super::Companion;

impl Companion {
    /// Whether the session in the `Cookie` header `cookies` is `name`'s, with
    /// a passkey or a second step behind it, as LosOS Login says. `false`
    /// too when it does not answer.
    pub(crate) fn signed_in_twice(&self, name: &str, cookies: &str) -> bool {
        self.session(cookies).is_some_and(|(who, level)| {
            who == name && Level::from_number(level) == Some(Level::TwoFactor)
        })
    }

    fn session(&self, cookies: &str) -> Option<(String, i64)> {
        let session = Cookie::Session.read(cookies)?;
        let said = self.state(session.expose()).unwrap_or_else(|error| {
            tracing::warn!(%error, "LosOS Login could not be asked about a session");
            None
        })?;
        let data = said.get("data")?;
        let name = data.get("username")?.as_str()?.to_string();
        Some((name, data.get("authentication_level")?.as_i64()?))
    }

    fn state(&self, session: &str) -> std::io::Result<Option<serde_json::Value>> {
        let mut stream = TcpStream::connect(&self.login)?;
        stream.set_read_timeout(Some(Duration::from_secs(10)))?;
        stream.set_write_timeout(Some(Duration::from_secs(10)))?;
        let cookie = Cookie::Session.name();
        write!(
            stream,
            "GET /auth/api/state HTTP/1.1\r\nHost: {}\r\nCookie: {cookie}={session}\r\n\
             Connection: close\r\n\r\n",
            self.login
        )?;
        stream.flush()?;
        let inner = crate::access::Inner::read(BufReader::new(stream))?;
        Ok((inner.status() == 200).then(|| inner.into_body()))
    }
}

#[cfg(test)]
mod tests;
