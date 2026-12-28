//! Sending events into rooms, and taking one back.

use alloc::format;
use alloc::string::String;

use serde_json::{json, Value};

use super::{ChatError, Encoded as _, Service};

/// One notice into a room: plain text and the same as HTML.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, new)]
pub struct Notice {
    text: String,
    html: String,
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
mod tests;
