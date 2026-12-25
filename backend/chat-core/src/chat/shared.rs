//! The rooms two people of this box are both in, for the card a person's
//! name opens. What is said there stays sealed: only a room's name and when
//! the other person last wrote leave the homeserver.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::cmp::Reverse;

use serde::Serialize;
use serde_json::{json, Value};

use super::{ChatError, Encoded as _, Service};

/// One room two people share.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get)]
pub struct SharedRoom {
    id: String,
    /// The room's own name; a direct chat usually has none.
    name: Option<String>,
    direct: bool,
    /// When the other person last wrote, in milliseconds; `None` for never.
    at: Option<u64>,
}

impl Service<'_> {
    /// The rooms both `viewer` and `other` have joined, at most 30, direct
    /// chats first, then by when `other` last wrote.
    ///
    /// # Errors
    /// When the homeserver cannot be asked or refuses it.
    pub fn shared_rooms(&self, viewer: &str, other: &str) -> Result<Vec<SharedRoom>, ChatError> {
        // Everything is asked as `viewer`, so nothing they could not open
        // themselves is in it.
        let theirs = self.joined_rooms(other)?;
        let mut both: Vec<String> = self
            .joined_rooms(viewer)?
            .into_iter()
            .filter(|room| theirs.contains(room))
            .collect();
        let me = self.user_id(viewer);
        let them = self.user_id(other);
        let direct = self.direct_with(&me, &them)?;
        both.sort_by_key(|room| !direct.contains(room));
        both.truncate(30);
        let mut rooms = Vec::new();
        for id in both {
            let made = self.state_as(&me, &id, "m.room.create")?;
            if made.is_some_and(|event| event["type"] == "m.space") {
                continue;
            }
            rooms.push(SharedRoom {
                name: self.name_as(&me, &id)?,
                direct: direct.contains(&id),
                at: self.last_wrote(&me, &them, &id)?,
                id,
            });
        }
        rooms.sort_by_key(|room| (!room.direct, Reverse(room.at)));
        Ok(rooms)
    }

    /// `GET path` of the client API as `user`; `None` when there is nothing
    /// there or `user` may not see it.
    fn read_as(&self, user: &str, path: &str) -> Result<Option<Value>, ChatError> {
        let path = format!("/_matrix/client/v3/{path}");
        let answer = self.call_as(user, "GET", &path, None)?;
        match answer.status() {
            200 => Ok(Some(answer.into_body())),
            403 | 404 => Ok(None),
            _ => Err(answer.refusal()),
        }
    }

    fn state_as(&self, user: &str, room: &str, kind: &str) -> Result<Option<Value>, ChatError> {
        self.read_as(user, &format!("rooms/{}/state/{kind}", room.encoded()))
    }

    fn name_as(&self, user: &str, room: &str) -> Result<Option<String>, ChatError> {
        let event = self.state_as(user, room, "m.room.name")?;
        let name = event.as_ref().and_then(|content| content["name"].as_str());
        Ok(name
            .map(str::trim)
            .filter(|given| !given.is_empty())
            .map(str::to_string))
    }

    /// The rooms `me` marked as a direct chat with `them`.
    fn direct_with(&self, me: &str, them: &str) -> Result<Vec<String>, ChatError> {
        let marked = self.read_as(me, &format!("user/{}/account_data/m.direct", me.encoded()))?;
        let rooms = marked.as_ref().and_then(|people| people[them].as_array());
        Ok(rooms
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_string)
            .collect())
    }

    fn last_wrote(&self, me: &str, them: &str, room: &str) -> Result<Option<u64>, ChatError> {
        let filter = json!({
            "senders": [them],
            "types": ["m.room.message", "m.room.encrypted"],
        });
        let path = format!(
            "rooms/{}/messages?dir=b&limit=1&filter={}",
            room.encoded(),
            filter.to_string().encoded()
        );
        let page = self.read_as(me, &path)?;
        Ok(page.and_then(|answer| answer["chunk"][0]["origin_server_ts"].as_u64()))
    }
}

#[cfg(test)]
mod tests;
