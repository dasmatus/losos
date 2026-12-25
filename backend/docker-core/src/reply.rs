//! What a daemon answered, and whether that is a yes.

use crate::Unlocking;
use alloc::borrow::ToOwned as _;
use alloc::format;
use alloc::string::{String, ToString as _};
use serde_json::Value;
use thiserror::Error;

/// A daemon's answer: its status, and its body as JSON, null when empty.
#[derive(Clone, Debug, PartialEq)]
pub struct Reply {
    pub status: u16,
    pub body: Value,
}

/// A daemon's no, with what was asked and the daemon's own message.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
#[error("{asked}: {status}: {said}")]
pub struct Refused {
    pub asked: String,
    pub status: u16,
    pub said: String,
}

/// An answer without the one thing it was asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum Missing {
    #[error("no version in the answer")]
    EngineVersion,
    #[error("the node has no version")]
    NodeVersion,
    #[error("the Swarm has no version")]
    SwarmVersion,
    #[error("the Swarm has no unlock key")]
    UnlockKey,
}

impl Reply {
    /// A body that is no JSON is kept as the text it is.
    #[must_use]
    pub fn read(status: u16, raw: &[u8]) -> Self {
        let body = if raw.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(raw)
                .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(raw).into()))
        };
        Self { status, body }
    }

    /// The body of a call that must answer 200.
    ///
    /// # Errors
    /// It answered anything else.
    pub fn ok(self, method: &str, path: &str) -> Result<Value, Refused> {
        if self.status == 200 {
            return Ok(self.body);
        }
        let message = self.body["message"].as_str().map(str::to_owned);
        let said = message.unwrap_or_else(|| self.body.to_string());
        Err(self.refused(&format!("{method} {path}"), said))
    }

    /// Whether the mesh network is there; it may have been already.
    ///
    /// # Errors
    /// The engine did not make it.
    pub fn network(&self) -> Result<(), Refused> {
        match self.status {
            200 | 201 | 409 => Ok(()),
            _ => Err(self.refused("POST /networks/create", self.message())),
        }
    }

    /// Whether the engine is out of its Swarm. 503 is one that was in none,
    /// which is where leaving ends up anyway.
    ///
    /// # Errors
    /// The engine did not leave.
    pub fn left(&self) -> Result<(), Refused> {
        match self.status {
            200 | 503 => Ok(()),
            _ => Err(self.refused("POST /swarm/leave", self.body.to_string())),
        }
    }

    /// What a locked engine said to a key.
    ///
    /// # Errors
    /// The engine refused for any reason but a wrong key.
    pub fn unlocking(&self) -> Result<Unlocking, Refused> {
        let said = self.message();
        match self.status {
            200 => Ok(Unlocking::Opened),
            // 401: another Swarm's key. 400: not the shape of a key.
            400 | 401 => Ok(Unlocking::WrongKey),
            _ if said.contains("swarm component could not be started") => Ok(Unlocking::Stopped),
            _ => Err(self.refused("POST /swarm/unlock", said)),
        }
    }

    /// The engine's version out of `/version`.
    ///
    /// # Errors
    /// The answer has none.
    pub fn engine_version(answer: &Value) -> Result<String, Missing> {
        let version = answer["Version"].as_str().map(str::to_owned);
        version.ok_or(Missing::EngineVersion)
    }

    /// The key out of `/swarm/unlockkey`.
    ///
    /// # Errors
    /// The answer has none: autolock is off.
    pub fn unlock_key(answer: &Value) -> Result<String, Missing> {
        let key = answer["UnlockKey"].as_str().filter(|key| !key.is_empty());
        key.map(str::to_owned).ok_or(Missing::UnlockKey)
    }

    fn message(&self) -> String {
        self.body["message"].as_str().unwrap_or_default().to_owned()
    }

    fn refused(&self, asked: &str, said: String) -> Refused {
        Refused {
            asked: asked.to_owned(),
            status: self.status,
            said,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Reply;
    use alloc::string::ToString as _;

    #[test]
    fn a_refusal_says_the_daemons_message_or_all_of_its_answer() {
        let said = |raw: &[u8]| Reply::read(500, raw).ok("GET", "/info").unwrap_err();
        let message = said(br#"{"message":"no"}"#);
        assert_eq!(message.to_string(), "GET /info: 500: no");
        assert_eq!(said(b"").to_string(), "GET /info: 500: null");
        assert_eq!(said(b"gone").to_string(), r#"GET /info: 500: "gone""#);
    }
}
