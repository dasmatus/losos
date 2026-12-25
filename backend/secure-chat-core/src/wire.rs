//! What goes over the socket to simplex-chat, and where that may be.

use alloc::string::String;
use core::net::SocketAddr;

use serde_json::{json, Value};

use crate::Error;

/// One command in, the `resp` object of the answer out; `chatCmdError`
/// responses are `Ok(resp)` and mapped by the caller. `Err` is a
/// transport or answer-shape failure; payloads name types, never
/// message text or links.
pub trait Transport: Send + Sync {
    /// # Errors
    /// When simplex-chat cannot be reached or refuses the command.
    fn call(&self, cmd: &str) -> Result<Value, Error>;
}

/// The address of a simplex-chat on this box.
pub struct Loopback;

impl Loopback {
    /// `host:port` or `ws://host:port` on loopback; `None` otherwise.
    #[must_use]
    pub fn parse(addr: &str) -> Option<SocketAddr> {
        let trimmed = addr.trim();
        let authority = trimmed.strip_prefix("ws://").unwrap_or(trimmed);
        let sock: SocketAddr = authority.parse().ok()?;
        sock.ip().is_loopback().then_some(sock)
    }
}

/// The text frames of one command and its answer, told from others' by the
/// `corrId` it holds.
pub struct Frame(pub String);

impl Frame {
    /// The frame that asks for `cmd`.
    ///
    /// # Errors
    /// The frame is not JSON, which its shape rules out.
    pub fn request(&self, cmd: &str) -> Result<String, Error> {
        let request = json!({ "corrId": self.0, "cmd": cmd });
        serde_json::to_string(&request).map_err(|_| Error::SimpleX("json".into()))
    }

    /// The `resp` object of `text`, or `None` for a frame that answers
    /// something else.
    ///
    /// # Errors
    /// The frame is not JSON, or it is ours and holds no `resp`.
    pub fn answer(&self, text: &str) -> Result<Option<Value>, Error> {
        let Ok(frame) = serde_json::from_str::<Value>(text) else {
            return Err(Error::SimpleX("invalid frame".into()));
        };
        if frame.get("corrId").and_then(Value::as_str) != Some(self.0.as_str()) {
            return Ok(None);
        }
        let resp = frame.get("resp").cloned();
        resp.map(Some)
            .ok_or_else(|| Error::SimpleX("no resp in answer".into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_our_own_answer_is_taken() {
        let frame = Frame("losos-1-0".into());
        assert_eq!(
            frame.request("/users").unwrap(),
            r#"{"corrId":"losos-1-0","cmd":"/users"}"#
        );
        let ours = r#"{"corrId":"losos-1-0","resp":{"type":"cmdOk"}}"#;
        assert_eq!(
            frame.answer(ours).unwrap(),
            Some(json!({ "type": "cmdOk" }))
        );
        let event = r#"{"resp":{"type":"newChatItems"}}"#;
        assert_eq!(frame.answer(event).unwrap(), None);
        let other = r#"{"corrId":"losos-1-1"}"#;
        assert_eq!(frame.answer(other).unwrap(), None);
        assert!(frame.answer(r#"{"corrId":"losos-1-0"}"#).is_err());
        assert!(frame.answer("not JSON").is_err());
    }

    #[test]
    fn only_a_number_on_loopback_is_an_address() {
        assert!(Loopback::parse("127.0.0.1:5225").is_some());
        assert!(Loopback::parse("[::1]:5225").is_some());
        assert!(Loopback::parse("localhost:5225").is_none());
        assert!(Loopback::parse("192.0.2.1:5225").is_none());
        let named = Loopback::parse("ws://127.0.0.1:5225").unwrap();
        assert!(named.ip().is_loopback());
    }
}
