//! What a person is shown of their own `SimpleX` profile.

use alloc::string::String;

use serde::Serialize;

/// A `SimpleX` contact of one person's profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get, with(name), build)]
pub struct Contact {
    /// `SimpleX` `contactId`, scoped to the person's own profile.
    id: i64,
    /// The name the contact is shown as.
    name: String,
    /// Whether the connection is `ready`.
    ready: bool,
}

/// One conversation in a person's profile: a contact or a group.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get, build)]
pub struct Chat {
    /// `"contact"` or `"group"`.
    kind: String,
    /// `SimpleX` `contactId` / `groupId`, scoped to the profile.
    id: i64,
    /// The contact or group name shown.
    name: String,
    /// Whether the conversation can be used (connection `ready`, or
    /// group membership active).
    ready: bool,
}

/// One text message in a conversation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get, edit(from), build)]
pub struct Message {
    /// `SimpleX` `itemId`.
    id: i64,
    /// `itemTs`.
    at: String,
    /// Whether this person sent it (`directSnd`/`groupSnd`), not
    /// received it (`directRcv`/`groupRcv`).
    mine: bool,
    /// The sender's display name; empty for messages this person sent.
    from: String,
    /// The message text.
    text: String,
}
