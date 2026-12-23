//! Who is in the rooms LosOS Tag's assistants are in, from the member
//! events each assistant's own sync carries. Memory only: an assistant's
//! first sync names everyone again.

use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde_json::Value;

use super::TAG_PREFIX;

/// The people and assistants of each room, invited ones included.
#[derive(Default)]
pub struct Rooms {
    inner: Mutex<HashMap<String, HashSet<String>>>,
}

impl Rooms {
    fn all(&self) -> MutexGuard<'_, HashMap<String, HashSet<String>>> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Take in one `m.room.member` event.
    pub(crate) fn seen(&self, room: &str, event: &Value) {
        let user = event.get("state_key").and_then(Value::as_str);
        let membership = event.pointer("/content/membership").and_then(Value::as_str);
        let (Some(user), Some(membership)) = (user, membership) else {
            return;
        };
        if matches!(membership, "join" | "invite") {
            self.all()
                .entry(room.to_string())
                .or_default()
                .insert(user.to_string());
        } else {
            self.left(room, user);
        }
    }

    /// `user` is in `room` no more.
    pub(crate) fn left(&self, room: &str, user: &str) {
        let mut all = self.all();
        if let Some(members) = all.get_mut(room) {
            members.remove(user);
            if members.is_empty() {
                all.remove(room);
            }
        }
    }

    /// Whether the assistant `localpart` (`tag-<slug>`) is in `room`.
    pub(crate) fn holds(&self, room: &str, localpart: &str) -> bool {
        self.all().get(room).is_some_and(|members| {
            members
                .iter()
                .any(|user| super::localpart(user).as_deref() == Some(localpart))
        })
    }

    /// The assistant `sender` is alone with in `room`: there every message
    /// is an ask, and in any other room only one that names it.
    pub(crate) fn alone_with(&self, room: &str, sender: &str) -> Option<String> {
        let all = self.all();
        let members = all.get(room)?;
        if members.len() != 2 || !members.contains(sender) {
            return None;
        }
        members
            .iter()
            .filter_map(|user| super::localpart(user))
            .find(|name| name.starts_with(TAG_PREFIX))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn member(user: &str, membership: &str) -> Value {
        json!({ "type": "m.room.member", "state_key": user, "content": { "membership": membership } })
    }

    #[test]
    fn a_person_and_one_assistant_are_alone_until_someone_is_invited() {
        let rooms = Rooms::default();
        rooms.seen("!a", &member("@eva:box.local", "join"));
        rooms.seen("!a", &member("@tag-scribe:box.local", "join"));
        let alone = rooms.alone_with("!a", "@eva:box.local");
        assert_eq!(alone.as_deref(), Some("tag-scribe"));
        rooms.seen("!a", &member("@peter:box.local", "invite"));
        assert_eq!(rooms.alone_with("!a", "@eva:box.local"), None);
        rooms.seen("!a", &member("@peter:box.local", "leave"));
        assert!(rooms.alone_with("!a", "@eva:box.local").is_some());
    }

    #[test]
    fn a_room_holds_only_the_assistants_in_it() {
        let rooms = Rooms::default();
        rooms.seen("!a", &member("@tag-scribe:box.local", "invite"));
        assert!(rooms.holds("!a", "tag-scribe"));
        assert!(!rooms.holds("!a", "tag-reviewer"));
        assert!(!rooms.holds("!b", "tag-scribe"));
        rooms.left("!a", "@tag-scribe:box.local");
        assert!(!rooms.holds("!a", "tag-scribe"));
    }
}
