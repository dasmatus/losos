//! Rooms with one of the box's own accounts in them, to post what happens:
//! a repository's, and what every such room is made with.

use alloc::format;
use alloc::string::String;

use serde_json::{json, Value};

use super::{ChatError, Encoded as _, Service};

/// A repository a room is made for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoRoom {
    /// The room's name.
    pub name: String,
    /// The repository's page, for the topic.
    pub url: String,
    /// Anyone may join, from any box.
    pub public: bool,
}

impl RepoRoom {
    /// The room as it is asked for, with `bot` invited. Anyone may join the
    /// room of a public repository; the room of any other is by invitation.
    fn wanted(&self, bot: &str) -> Value {
        json!({
            "name": self.name,
            "topic": format!("LosOS Repos: {}", self.url),
            "preset": if self.public { "public_chat" } else { "private_chat" },
            "visibility": "private",
            "invite": [bot],
        })
    }
}

impl Service<'_> {
    /// Make a room for a repository as `user_id`, its administrator, with
    /// the account `bot` in it, and return its ID.
    ///
    /// # Errors
    /// When the homeserver cannot be asked or refuses the room.
    pub fn repo_room(
        &self,
        user_id: &str,
        bot: &str,
        repo: &RepoRoom,
    ) -> Result<String, ChatError> {
        self.room_with(user_id, bot, &repo.wanted(bot))
    }

    /// Make the room `wanted` as `user_id` and let the invited `bot` join.
    pub(super) fn room_with(
        &self,
        user_id: &str,
        bot: &str,
        wanted: &Value,
    ) -> Result<String, ChatError> {
        let made = self.call_as(
            user_id,
            "POST",
            "/_matrix/client/v3/createRoom",
            Some(wanted),
        )?;
        let room = made.granted("room_id")?;
        self.join(&room, bot)?;
        Ok(room)
    }

    /// Join `user_id` to a room it was invited to.
    ///
    /// # Errors
    /// When the homeserver cannot be asked or refuses it.
    pub fn join(&self, room: &str, user_id: &str) -> Result<(), ChatError> {
        let path = format!("/_matrix/client/v3/rooms/{}/join", room.encoded());
        let joined = self.call_as(user_id, "POST", &path, Some(&json!({})))?;
        joined.accepted().map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::super::scripted::Scripted;
    use super::{json, RepoRoom};

    #[test]
    fn a_private_repository_s_room_is_by_invitation() {
        let hs = Scripted::always(json!({ "room_id": "!r:mattbox.local" }));
        let repo = RepoRoom {
            name: "site".into(),
            url: "https://mattbox.local/repos/eva/site".into(),
            public: false,
        };
        let room = hs.service().repo_room("@eva:b", "@losos-repos:b", &repo);
        assert_eq!(room.unwrap(), "!r:mattbox.local");
        let wanted = repo.wanted("@losos-repos:b");
        assert_eq!(wanted["preset"], "private_chat");
        assert_eq!(
            wanted["topic"],
            "LosOS Repos: https://mattbox.local/repos/eva/site"
        );
        assert_eq!(
            hs.last().path,
            "/_matrix/client/v3/rooms/%21r%3Amattbox.local/join?user_id=%40losos-repos%3Ab"
        );
    }
}
