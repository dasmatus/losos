//! Sending events into rooms, and taking one back.

use alloc::format;
use alloc::string::String;

use serde_json::{json, Value};

use super::{ChatError, Encoded as _, Service};

/// One notice into a room: plain text and the same as HTML.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    pub text: String,
    pub html: String,
}

impl Service<'_> {
    /// Send an event into `room` as `user_id`, once for each `txn`, and
    /// return the event's ID if the homeserver gives one.
    ///
    /// # Errors
    /// When the homeserver cannot be asked or refuses the event.
    pub fn send(
        &self,
        room: &str,
        (kind, txn): (&str, &str),
        user_id: &str,
        content: &Value,
    ) -> Result<Option<String>, ChatError> {
        let path = format!(
            "/_matrix/client/v3/rooms/{}/send/{}/{}",
            room.encoded(),
            kind.encoded(),
            txn.encoded()
        );
        let sent = self.call_as(user_id, "PUT", &path, Some(content))?;
        let sent = sent.accepted()?;
        Ok(sent.text("event_id").map(Into::into))
    }

    /// The event ID of [`Service::send`], for a caller that needs it.
    ///
    /// # Errors
    /// When there is none.
    pub fn event_id(sent: Option<String>) -> Result<String, ChatError> {
        sent.ok_or_else(|| ChatError::odd("the homeserver answered without an event id"))
    }

    /// Redact an event as its sender `user_id`, which the homeserver always
    /// allows. A second try is the same redaction.
    ///
    /// # Errors
    /// When the homeserver cannot be asked or refuses it.
    pub fn redact(
        &self,
        room: &str,
        event: &str,
        user_id: &str,
        reason: &str,
    ) -> Result<(), ChatError> {
        // One transaction per event.
        let event = event.encoded();
        let path = format!(
            "/_matrix/client/v3/rooms/{}/redact/{event}/losos-moderation-{}",
            room.encoded(),
            event.replace('%', "")
        );
        let why = json!({ "reason": reason });
        let out = self.call_as(user_id, "PUT", &path, Some(&why))?;
        out.accepted().map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::super::scripted::Scripted;
    use super::{json, Service};

    #[test]
    fn an_event_goes_once_as_the_account_that_says_it() {
        let hs = Scripted::always(json!({ "event_id": "$sent" }));
        let content = json!({ "body": "hello" });
        let kind = ("m.room.message", "losos-repos-1-2");
        let sent = hs.service().send("!r:b", kind, "@bot:b", &content);
        assert_eq!(sent.unwrap().as_deref(), Some("$sent"));
        let call = hs.last();
        assert_eq!((call.method.as_str(), &call.body), ("PUT", &content));
        assert_eq!(
            call.path,
            "/_matrix/client/v3/rooms/%21r%3Ab/send/m.room.message/losos-repos-1-2?user_id=%40bot%3Ab"
        );
        assert!(Service::event_id(None).is_err());
    }

    #[test]
    fn a_redaction_is_the_sender_s_and_the_same_one_twice() {
        let hs = Scripted::always(json!({}));
        let done = hs.service().redact("!r:b", "$ev", "@eva:b", "rude");
        assert!(done.is_ok());
        let call = hs.last();
        assert_eq!(call.body, json!({ "reason": "rude" }));
        assert_eq!(
            call.path,
            "/_matrix/client/v3/rooms/%21r%3Ab/redact/%24ev/losos-moderation-24ev?user_id=%40eva%3Ab"
        );
    }
}
