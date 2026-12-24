//! One room message as LosOS Tag hears it: who said it, whom it names, and
//! the question left once the names in front of it are gone.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde_json::Value;

use super::State;

/// A text message a person sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heard {
    pub id: String,
    pub sender: String,
    pub text: String,
    /// The Matrix ids in `m.mentions`, where every Matrix app puts the
    /// people a message names or replies to.
    pub named: Vec<String>,
}

impl Heard {
    /// A message worth hearing. Notices are not (assistants and LosOS Repos
    /// post those), and neither is an edit: it would ask the question again.
    #[must_use]
    pub fn read(event: &Value) -> Option<Self> {
        let content = event.get("content")?;
        let word = |value: &Value, key: &str| value.get(key)?.as_str().map(str::to_string);
        let edits = content
            .pointer("/m.relates_to/rel_type")
            .and_then(Value::as_str)
            == Some("m.replace");
        if word(event, "type")? != "m.room.message"
            || word(content, "msgtype")? != "m.text"
            || edits
        {
            return None;
        }
        let named = content
            .pointer("/m.mentions/user_ids")
            .and_then(Value::as_array)
            .map_or_default(|users| {
                users
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            });
        Some(Heard {
            id: word(event, "event_id")?,
            sender: word(event, "sender")?,
            text: word(content, "body").filter(|body| !body.trim().is_empty())?,
            named,
        })
    }

    /// The text without the assistants' handles it opens with. A message
    /// that is nothing but handles stays as it is.
    #[must_use]
    pub fn question(&self, state: &State) -> String {
        let mut rest = self.text.trim();
        while rest.starts_with('@') {
            let (handle, after) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
            if state.reached(handle, &[]).is_empty() {
                break;
            }
            rest = after.trim_start();
        }
        if rest.is_empty() {
            rest = self.text.trim();
        }
        rest.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn message(content: &Value) -> Value {
        json!({ "type": "m.room.message", "event_id": "$1", "sender": "@eva:box.local", "content": content })
    }

    fn question(body: &str) -> String {
        Heard::read(&message(&json!({ "msgtype": "m.text", "body": body })))
            .expect("a text message")
            .question(&State::seeded())
    }

    #[test]
    fn the_names_every_matrix_app_sends_are_read() {
        let heard = Heard::read(&message(&json!({
            "msgtype": "m.text",
            "body": "Scribe: when is the freeze?",
            "m.mentions": { "user_ids": ["@tag-scribe:box.local"] },
        })))
        .unwrap();
        assert_eq!(heard.named, ["@tag-scribe:box.local"]);
    }

    #[test]
    fn notices_edits_and_encrypted_messages_are_not_heard() {
        let notice = json!({ "msgtype": "m.notice", "body": "is thinking" });
        assert_eq!(Heard::read(&message(&notice)), None);
        let edit = json!({
            "msgtype": "m.text", "body": "* @losos again",
            "m.relates_to": { "rel_type": "m.replace", "event_id": "$0" },
        });
        assert_eq!(Heard::read(&message(&edit)), None);
        let sealed = json!({ "type": "m.room.encrypted", "event_id": "$1", "sender": "@eva:box.local", "content": {} });
        assert_eq!(Heard::read(&sealed), None);
    }

    #[test]
    fn a_question_on_the_handles_own_line_is_kept() {
        assert_eq!(question("@LosOS which ferry?"), "which ferry?");
        assert_eq!(
            question("@tag-losos-tag:box.local which ferry?\nThe late one?"),
            "which ferry?\nThe late one?"
        );
        assert_eq!(question("@eva said Friday"), "@eva said Friday");
        assert_eq!(question("@LosOS"), "@LosOS");
    }
}
