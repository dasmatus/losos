//! The rooms two people of this box are both in, for the card a person's
//! name opens. What is said there stays sealed: only a room's name and when
//! the other person last wrote leave the homeserver.

use serde::Serialize;
use serde_json::{json, Value};

use super::super::{encode, Chat, ChatError};

/// One room two people share.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct SharedRoom {
    pub id: String,
    /// The room's own name; a direct chat usually has none.
    pub name: Option<String>,
    pub direct: bool,
    /// When the other person last wrote, in milliseconds; `None` for never.
    pub at: Option<u64>,
}

/// How many rooms one answer asks the homeserver about.
#[derive(Clone, Copy)]
enum Most {
    Rooms,
}

impl Most {
    fn count(self) -> usize {
        match self {
            Most::Rooms => 30,
        }
    }
}

impl Chat {
    /// The rooms both `viewer` and `other` have joined, direct chats first,
    /// then by when `other` last wrote. Everything is asked as `viewer`, so
    /// nothing they could not open themselves is in it.
    pub(crate) fn shared_rooms(
        &self,
        viewer: &str,
        other: &str,
    ) -> Result<Vec<SharedRoom>, ChatError> {
        let theirs = self.joined_rooms(other)?;
        let mut both: Vec<String> = self
            .joined_rooms(viewer)?
            .into_iter()
            .filter(|room| theirs.contains(room))
            .collect();
        let me = self.user_id(viewer)?;
        let them = self.user_id(other)?;
        let direct = self.direct_with(&me, &them)?;
        both.sort_by_key(|room| !direct.contains(room));
        both.truncate(Most::Rooms.count());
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
        rooms.sort_by_key(|room| (!room.direct, std::cmp::Reverse(room.at)));
        Ok(rooms)
    }

    /// `GET path` of the client API as `user`; `None` when there is nothing
    /// there or `user` may not see it.
    fn read_as(&self, user: &str, path: &str) -> Result<Option<Value>, ChatError> {
        let inner = self.inner()?;
        let joint = if path.contains('?') { '&' } else { '?' };
        let answer = inner.homeserver.call(
            "GET",
            &format!("/_matrix/client/v3/{path}{joint}user_id={}", encode(user)),
            &inner.as_token()?,
            None,
        )?;
        match answer.status {
            200 => Ok(Some(answer.body)),
            403 | 404 => Ok(None),
            status => Err(ChatError::Homeserver {
                status,
                errcode: answer.errcode(),
            }),
        }
    }

    fn state_as(&self, user: &str, room: &str, kind: &str) -> Result<Option<Value>, ChatError> {
        self.read_as(user, &format!("rooms/{}/state/{kind}", encode(room)))
    }

    fn name_as(&self, user: &str, room: &str) -> Result<Option<String>, ChatError> {
        let event = self.state_as(user, room, "m.room.name")?;
        let name = event.as_ref().and_then(|content| content["name"].as_str());
        Ok(name
            .map(str::trim)
            .filter(|n| !n.is_empty())
            .map(str::to_string))
    }

    /// The rooms `me` marked as a direct chat with `them`.
    fn direct_with(&self, me: &str, them: &str) -> Result<Vec<String>, ChatError> {
        let marked = self.read_as(me, &format!("user/{}/account_data/m.direct", encode(me)))?;
        let rooms = marked.as_ref().and_then(|people| people[them].as_array());
        Ok(rooms.map_or_default(|list| {
            list.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        }))
    }

    fn last_wrote(&self, me: &str, them: &str, room: &str) -> Result<Option<u64>, ChatError> {
        let filter = json!({
            "senders": [them],
            "types": ["m.room.message", "m.room.encrypted"],
        });
        let path = format!(
            "rooms/{}/messages?dir=b&limit=1&filter={}",
            encode(room),
            encode(&filter.to_string())
        );
        let page = self.read_as(me, &path)?;
        Ok(page.and_then(|answer| answer["chunk"][0]["origin_server_ts"].as_u64()))
    }
}
