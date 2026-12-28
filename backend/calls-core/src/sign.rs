//! How a call introduces itself on the pages it rings, and whether it does.
//!
//! In a chat of two every call rings. In a larger room one rings when its
//! caller may notify the whole room, which is MSC4075's rule and the one
//! LosOS Chat goes by.

use alloc::borrow::ToOwned;
use alloc::string::String;

use serde_json::Value;

use crate::ids::UserId;

/// A call's caller and room, as the homeserver names them to the caller.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, new)]
pub struct Sign {
    caller_name: String,
    /// The room's name, in a room of more than two.
    room_name: Option<String>,
}

impl Sign {
    /// The sign of a chat of two, from `joined_members`' answer; the
    /// person's own name stands in for one they did not set.
    #[must_use]
    pub fn of_two(members: &Value, caller: &UserId) -> Self {
        let caller_name = members
            .get("joined")
            .and_then(Value::as_object)
            .and_then(|people| people.get(caller.as_str()))
            .and_then(|person| person.get("display_name"))
            .and_then(Value::as_str)
            .filter(|name| !name.trim().is_empty())
            .map_or_else(|| Self::short_name(caller), str::to_owned);
        Sign {
            caller_name,
            room_name: None,
        }
    }

    /// The same sign in a larger room, named by its `m.room.name`.
    #[must_use]
    pub fn in_room(self, named: &Value) -> Self {
        let room_name = named.get("name").and_then(Value::as_str);
        Sign {
            room_name: room_name.map(str::to_owned),
            ..self
        }
    }

    /// Whether `joined_members`' answer lists more than two people.
    #[must_use]
    pub fn is_group(members: &Value) -> bool {
        let joined = members.get("joined").and_then(Value::as_object);
        joined.is_some_and(|people| people.len() > 2)
    }

    /// `eva` of `@eva:box`, for a person who set no name.
    fn short_name(user: &UserId) -> String {
        let name = user.as_str().trim_start_matches('@');
        name.split_once(':')
            .map_or(name, |(local, _)| local)
            .to_owned()
    }

    /// Whether the room's power levels let `user` notify everyone in it.
    #[must_use]
    pub fn may_notify(levels: &Value, user: &UserId) -> bool {
        let level = |at: &str| levels.pointer(at).and_then(Value::as_i64);
        let own = levels
            .get("users")
            .and_then(|users| users.get(user.as_str()))
            .and_then(Value::as_i64)
            .or_else(|| level("/users_default"))
            .unwrap_or(0);
        own >= level("/notifications/room").unwrap_or(50)
    }

    /// Whether `user` made a room of a version whose creators stand above
    /// its power levels and are not listed in them (12 and later).
    #[must_use]
    pub fn made_by(create: &Value, user: &UserId) -> bool {
        let content = create.get("content");
        let version = content
            .and_then(|content| content.get("room_version"))
            .and_then(Value::as_str)
            .and_then(|version| version.parse::<u32>().ok());
        let also = content
            .and_then(|content| content.get("additional_creators"))
            .and_then(Value::as_array)
            .is_some_and(|list| list.iter().any(|one| one.as_str() == Some(user.as_str())));
        let sender = create.get("sender").and_then(Value::as_str);
        version.is_some_and(|number| number >= 12) && (also || sender == Some(user.as_str()))
    }
}

#[cfg(test)]
mod tests;
