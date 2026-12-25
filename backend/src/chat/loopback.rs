//! The two servers on loopback: Synapse and LosOS Login.

use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

use losos_chat_core::chat::{Exchange, Nobody, SignedIn};
use serde_json::Value;

use super::{Asked, ChatError, Homeserver, LoginGate, Reply};

/// Synapse on loopback.
#[derive(losos_fields::Fields)]
#[fields(names(value), new)]
pub struct Loopback(String);

impl Loopback {
    /// One HTTP/1.0 exchange with the server at `addr`, of 8 MiB at most.
    fn exchange(addr: &str, request: &[u8]) -> Result<Exchange, ChatError> {
        let to = addr
            .to_socket_addrs()
            .ok()
            .and_then(|mut found| found.next())
            .ok_or(ChatError::NotUp)?;
        let stream = TcpStream::connect_timeout(&to, Duration::from_secs(3))
            .map_err(|_| ChatError::NotUp)?;
        let raw = Self::talk(stream, request).map_err(|error| {
            tracing::warn!(%error, %addr, "loopback exchange failed");
            ChatError::NotUp
        })?;
        let status = crate::signin::status_code(&raw).ok_or(ChatError::NotUp)?;
        Exchange::read(status, &raw).ok_or(ChatError::NotUp)
    }

    fn talk(mut stream: TcpStream, request: &[u8]) -> std::io::Result<Vec<u8>> {
        stream.set_read_timeout(Some(Duration::from_secs(20)))?;
        stream.set_write_timeout(Some(Duration::from_secs(5)))?;
        stream.write_all(request)?;
        let mut raw = Vec::new();
        stream.take(8 * 1024 * 1024).read_to_end(&mut raw)?;
        Ok(raw)
    }
}

impl Homeserver for Loopback {
    fn call(
        &self,
        method: &str,
        path: &str,
        token: &str,
        body: Option<&Value>,
    ) -> Result<Reply, ChatError> {
        let request = Exchange::call(&self.0, (method, path), token, body)?;
        Self::exchange(&self.0, request.as_bytes()).map(Exchange::into_reply)
    }
}

/// LosOS Login on loopback, asked the question nginx asks it
/// before every `/api/` request.
#[derive(losos_fields::Fields)]
#[fields(names(value), new)]
pub struct LoginService(String);

impl LoginGate for LoginService {
    fn ask(&self, asked: &Asked) -> Result<SignedIn, ChatError> {
        let Some(request) = Exchange::question(&self.0, asked) else {
            return Ok(None);
        };
        match Loopback::exchange(&self.0, request.as_bytes())?.person() {
            Ok(person) => Ok(Some(person)),
            Err(Nobody::TurnedAway(status)) => {
                tracing::debug!(status, "LosOS Login turned a chat request away");
                Ok(None)
            }
            Err(Nobody::Unnamed(status)) => {
                tracing::debug!(status, "LosOS Login named nobody for a chat request");
                Ok(None)
            }
        }
    }
}
