//! Marking a message, and moving it.

use alloc::{
    string::{String, ToString},
    vec,
    vec::Vec,
};

use serde_json::{json, Map, Value};

use crate::fields::Fields;
use crate::{Answers, Id, Refused};

/// What a message may be changed to.
#[derive(Debug, Clone, PartialEq, Default, losos_fields::Fields)]
#[fields(with(seen), build)]
pub struct Change {
    seen: Option<bool>,
    flagged: Option<bool>,
    /// Move to this mailbox.
    mailbox: Option<String>,
}

impl Change {
    /// `POST /api/mail/messages/{id}`'s body: `seen`, `flagged`, `mailbox`.
    /// # Errors
    /// When it changes nothing, or names no mailbox there could be.
    pub fn parse(doc: &Value) -> Result<Change, Refused> {
        let fields = Fields::new(doc);
        let change = Change {
            seen: fields.flag("seen"),
            flagged: fields.flag("flagged"),
            mailbox: fields.text("mailbox").map(str::to_string),
        };
        if let Some(m) = &change.mailbox {
            Id::check(m)?;
        }
        if change == Change::default() {
            return Err(Refused::new(400, "nothing to change"));
        }
        Ok(change)
    }

    /// Only a move, to `mailbox`.
    #[must_use]
    pub fn to_folder(mailbox: &str) -> Change {
        Change {
            mailbox: Some(mailbox.to_string()),
            ..Change::default()
        }
    }

    #[must_use]
    pub fn calls(&self, account: &str, id: &str) -> Vec<Value> {
        let keyword = |on: bool| if on { Value::Bool(true) } else { Value::Null };
        let mut patch = Map::new();
        if let Some(seen) = self.seen {
            patch.insert("keywords/$seen".into(), keyword(seen));
        }
        if let Some(flagged) = self.flagged {
            patch.insert("keywords/$flagged".into(), keyword(flagged));
        }
        if let Some(to) = &self.mailbox {
            // A move replaces every folder the message was in.
            patch.insert("mailboxIds".into(), json!({ to.clone(): true }));
        }
        vec![json!(["Email/set", { "accountId": account, "update": { id: patch } }, "s"])]
    }

    /// Whether a change, or a deletion, was made.
    /// # Errors
    /// When the server would not make it.
    pub fn made(resp: &Value) -> Result<(), Refused> {
        let args = Answers::new(resp).of("Email/set", "s")?;
        match Answers::set_failure(args) {
            Some(why) if why.contains("not found") || why == "notFound" => {
                Err(Refused::no_message(404))
            }
            Some(why) => Err(Refused::new(422, why)),
            None => Ok(()),
        }
    }
}
