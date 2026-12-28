//! Who is in the rooms LosOS Tag's assistants are in, from the member
//! events each assistant's own sync carries. Memory only: an assistant's
//! first sync names everyone again.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::{String, ToString};

use serde_json::Value;

use super::{MatrixUser, TagName};

/// The people and assistants of each room, invited ones included.
#[derive(Debug, Default)]
pub struct Members {
    rooms: BTreeMap<String, BTreeSet<String>>,
}

impl Members {
    /// Take in one `m.room.member` event.
    pub fn seen(&mut self, room: &str, event: &Value) {
        let user = event.get("state_key").and_then(Value::as_str);
        let membership = event.pointer("/content/membership").and_then(Value::as_str);
        let (Some(user), Some(membership)) = (user, membership) else {
            return;
        };
        if matches!(membership, "join" | "invite") {
            self.rooms
                .entry(room.to_string())
                .or_default()
                .insert(user.to_string());
        } else {
            self.left(room, user);
        }
    }

    /// `user` is in `room` no more.
    pub fn left(&mut self, room: &str, user: &str) {
        if let Some(members) = self.rooms.get_mut(room) {
            members.remove(user);
            if members.is_empty() {
                self.rooms.remove(room);
            }
        }
    }

    /// Whether the assistant `localpart` (`tag-<slug>`) is in `room`.
    #[must_use]
    pub fn holds(&self, room: &str, localpart: &str) -> bool {
        self.rooms.get(room).is_some_and(|members| {
            members
                .iter()
                .any(|user| MatrixUser::new(user).localpart() == Some(localpart))
        })
    }

    /// The assistant `sender` is alone with in `room`: there every message
    /// is an ask, and in any other room only one that names it.
    #[must_use]
    pub fn alone_with(&self, room: &str, sender: &str) -> Option<String> {
        let members = self.rooms.get(room)?;
        if members.len() != 2 || !members.contains(sender) {
            return None;
        }
        members
            .iter()
            .filter_map(|user| MatrixUser::new(user).localpart())
            .find(|name| name.starts_with(TagName::Prefix.text()))
            .map(str::to_string)
    }
}

#[cfg(test)]
mod tests;
