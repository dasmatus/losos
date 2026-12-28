//! What the box's own agents say in a room: LosOS Repos's notices and the
//! answers of LosOS Tag's assistants, with the traces the chat folds away.

use alloc::format;
use alloc::string::String;

use serde::Serialize;
use serde_json::{json, Value};

use super::{ChatError, Encoded as _, Service};

/// One tool call that an agent turn already finished. Only completed calls
/// reach the chat: the wire field carries `{ id, name, arguments }`, and the
/// absence of the field means there were none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(build)]
pub struct AgentToolCall {
    /// The model's id for the call, used as a trace's secondary text.
    id: String,
    /// The tool that was called.
    name: String,
    /// The arguments exactly as the model wrote them, shown as code.
    arguments: String,
}

/// A new message of an agent's: the answer, and what led to it.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(build)]
pub struct AgentMessage<'a> {
    /// The answer.
    text: &'a str,
    /// The model's reasoning, when there is any.
    thinking: &'a str,
    /// Calls already finished in this turn.
    tool_calls: &'a [AgentToolCall],
}

impl AgentMessage<'_> {
    /// A notice of `text`, with the same as HTML when there is some.
    #[must_use]
    pub fn plain(text: &str, html: Option<&str>) -> Value {
        match html.filter(|given| !given.trim().is_empty()) {
            Some(html) => json!({
                "msgtype": "m.notice",
                "body": text,
                "format": "org.matrix.custom.html",
                "formatted_body": html,
            }),
            None => json!({ "msgtype": "m.notice", "body": text }),
        }
    }

    /// The event: the answer in `body`, the reasoning in
    /// `org.losos.thinking` and the calls in `org.losos.tool_calls`.
    #[must_use]
    pub fn content(&self) -> Value {
        let mut content = Self::plain(self.text, None);
        self.put_traces(&mut content);
        content
    }

    /// Add the traces to an event; one there is none of leaves no field.
    fn put_traces(&self, content: &mut Value) {
        if !self.thinking.trim().is_empty() {
            content["org.losos.thinking"] = json!(self.thinking);
        }
        if !self.tool_calls.is_empty() {
            content["org.losos.tool_calls"] = json!(self.tool_calls);
        }
    }
}

/// The replacement and traces of an edited agent message.
#[derive(Clone, Copy, losos_fields::Fields)]
#[fields(build)]
pub struct ThinkingEdit<'a> {
    /// The event the edit replaces.
    event_id: &'a str,
    /// The answer shown in the edited message.
    text: &'a str,
    /// The model's reasoning, when there is any.
    thinking: &'a str,
    /// Calls already finished in this turn.
    tool_calls: &'a [AgentToolCall],
}

impl ThinkingEdit<'_> {
    /// The event, an `m.replace` of the one line. A client that does not
    /// understand replacement shows the `* ` fallback; the chat reads
    /// `m.new_content`. The traces are in both.
    #[must_use]
    pub fn content(&self) -> Value {
        let message = AgentMessage {
            text: self.text,
            thinking: self.thinking,
            tool_calls: self.tool_calls,
        };
        let mut top = json!({
            "msgtype": "m.notice",
            "body": format!("* {}", self.text),
            "m.new_content": message.content(),
            "m.relates_to": { "rel_type": "m.replace", "event_id": self.event_id },
        });
        message.put_traces(&mut top);
        top
    }
}

impl Service<'_> {
    /// Show or end the typing indicator of the account `user_id`.
    ///
    /// # Errors
    /// When the homeserver cannot be asked or refuses it.
    pub fn typing(&self, room: &str, user_id: &str, typing: bool) -> Result<(), ChatError> {
        let body = if typing {
            json!({ "typing": true, "timeout": 30_000 })
        } else {
            json!({ "typing": false })
        };
        let path = format!(
            "/_matrix/client/v3/rooms/{}/typing/{}",
            room.encoded(),
            user_id.encoded()
        );
        let sent = self.call_as(user_id, "PUT", &path, Some(&body))?;
        sent.accepted().map(|_| ())
    }
}

#[cfg(test)]
mod tests;
