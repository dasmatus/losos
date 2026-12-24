//! How a call introduces itself on the pages it rings, and whether it does.
//!
//! In a chat of two every call rings. In a larger room one rings when its
//! caller may notify the whole room, which is MSC4075's rule and the one
//! LosOS Chat goes by.

use serde_json::Value;

use super::super::admit::{Refusal, UserId};
use super::super::rings::Sign;
use super::Synapse;
use crate::chat::Encoded as _;

impl Synapse {
    /// The caller's name and the room's; none when the call does not ring.
    pub(super) fn sign_of(
        &self,
        room: &str,
        caller: &UserId,
        token: &str,
    ) -> Result<Option<Sign>, Refusal> {
        let base = format!("/_matrix/client/v3/rooms/{}", room.encoded());
        let members = self.get(&format!("{base}/joined_members"), token)?;
        let joined = members.body.get("joined").and_then(Value::as_object);
        let group = joined.is_some_and(|people| people.len() > 2);
        let caller_name = joined
            .and_then(|people| people.get(caller.as_str()))
            .and_then(|person| person.get("display_name"))
            .and_then(Value::as_str)
            .filter(|name| !name.trim().is_empty())
            .map_or_else(|| Self::short_name(caller), str::to_owned);
        if !group {
            return Ok(Some(Sign {
                caller_name,
                room_name: None,
            }));
        }
        let state = |kind: &str| self.get(&format!("{base}/state/{kind}"), token);
        let levels = state("m.room.power_levels")?.body;
        if !Self::may_notify(&levels, caller) {
            let made = state("m.room.create?format=event")?.body;
            if !Self::made_by(&made, caller) {
                return Ok(None);
            }
        }
        let named = state("m.room.name")?.body;
        let room_name = named.get("name").and_then(Value::as_str);
        Ok(Some(Sign {
            caller_name,
            room_name: room_name.map(str::to_owned),
        }))
    }

    /// `eva` of `@eva:box`, for a person who set no name.
    fn short_name(user: &UserId) -> String {
        let name = user.as_str().trim_start_matches('@');
        name.split_once(':')
            .map_or(name, |(local, _)| local)
            .to_owned()
    }

    /// Whether the room's power levels let `user` notify everyone in it.
    fn may_notify(levels: &Value, user: &UserId) -> bool {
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
    fn made_by(create: &Value, user: &UserId) -> bool {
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
