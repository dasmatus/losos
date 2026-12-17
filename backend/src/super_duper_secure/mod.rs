//! Super duper secure messaging: one simplex-chat `SimpleX` CLI per box,
//! one `SimpleX` user per LosOS person, beside LosOS Chat and never in it.
//! Every call is serialised (simplex-chat has one active user), switches
//! to the person's user and reaches only their own conversations. No
//! message text, link or name is ever logged; errors carry types only.

#![forbid(unsafe_code)]

mod bridge;
mod chat_ops;
mod check;
mod forget;
mod parse;
#[cfg(test)]
mod tests;
mod ws;

pub use bridge::Bridge;
pub use check::Limit;
pub use ws::{Wait, WsTransport};

use std::fmt;

use serde::Serialize;
use serde_json::Value;

use self::{
    bridge::Held,
    check::{Answer, Typed},
    parse::Reply,
};

/// One command in, the `resp` object of the answer out; `chatCmdError`
/// responses are `Ok(resp)` and mapped by the caller. `Err` is a
/// transport or answer-shape failure; payloads name types, never
/// message text or links.
pub trait Transport: Send + Sync {
    /// # Errors
    /// When simplex-chat cannot be reached or refuses the command.
    fn call(&self, cmd: &str) -> Result<Value, Error>;
}

/// Why a super duper secure messaging operation could not happen.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The request itself was refused; the reason names the rule
    /// broken, never what was sent.
    #[error("invalid input: {0}")]
    Invalid(String),
    /// `SimpleX` answered `chatCmdError`; `0` is the error type string
    /// only, never message text.
    #[error("SimpleX refused: {0}")]
    ChatCmdError(String),
    /// `SimpleX` could not be reached or answered something unusable;
    /// `0` names an error type only.
    #[error("SimpleX error: {0}")]
    SimpleX(String),
    /// The address simplex-chat listens on is not loopback.
    #[error("SimpleX API address is not loopback")]
    NotLoopback,
    /// The person->userId users file could not be read or written.
    #[error("could not read or write the SimpleX users file")]
    Storage,
}

/// A `SimpleX` contact of one person's profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Contact {
    /// `SimpleX` `contactId`, scoped to the person's own profile.
    pub id: i64,
    /// The name the contact is shown as.
    pub name: String,
    /// Whether the connection is `ready`.
    pub ready: bool,
}

/// Which `SimpleX` conversation a chat operation targets; rendered as
/// `@<id>` for a contact, `#<id>` for a group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatRef {
    /// A one-to-one conversation with a contact.
    Contact(i64),
    /// A group conversation.
    Group(i64),
}

impl ChatRef {
    /// The conversation id, scoped to the person's own profile.
    #[must_use]
    pub fn id(self) -> i64 {
        match self {
            ChatRef::Contact(id) | ChatRef::Group(id) => id,
        }
    }

    /// `"contact"` or `"group"`.
    #[must_use]
    pub fn kind(self) -> &'static str {
        match self {
            ChatRef::Contact(_) => "contact",
            ChatRef::Group(_) => "group",
        }
    }

    /// `@<id>` / `#<id>`, the `SimpleX` command form.
    #[must_use]
    pub fn render(self) -> String {
        match self {
            ChatRef::Contact(id) => format!("@{id}"),
            ChatRef::Group(id) => format!("#{id}"),
        }
    }

    /// Build a [`ChatRef`] from `kind` (`"contact"`|`"group"`) and id.
    pub(crate) fn from_kind(kind: &str, id: i64) -> Result<ChatRef, Error> {
        match kind {
            "contact" => Ok(ChatRef::Contact(id)),
            "group" => Ok(ChatRef::Group(id)),
            _ => Err(Error::Invalid(
                "kind must be \"contact\" or \"group\"".into(),
            )),
        }
    }
}

impl fmt::Display for ChatRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.render())
    }
}

/// One conversation in a person's profile: a contact or a group.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Chat {
    /// `"contact"` or `"group"`.
    pub kind: String,
    /// `SimpleX` `contactId` / `groupId`, scoped to the profile.
    pub id: i64,
    /// The contact or group name shown.
    pub name: String,
    /// Whether the conversation can be used (connection `ready`, or
    /// group membership active).
    pub ready: bool,
}

/// One text message in a conversation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Message {
    /// `SimpleX` `itemId`.
    pub id: i64,
    /// `itemTs`.
    pub at: String,
    /// Whether this person sent it (`directSnd`/`groupSnd`), not
    /// received it (`directRcv`/`groupRcv`).
    pub mine: bool,
    /// The sender's display name; empty for messages this person sent.
    pub from: String,
    /// The message text.
    pub text: String,
}
