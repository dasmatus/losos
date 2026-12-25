//! What a person is shown of their own `SimpleX` profile.

use alloc::string::String;

use serde::Serialize;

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
