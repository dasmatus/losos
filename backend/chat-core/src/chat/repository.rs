//! Rooms with one of the box's own accounts in them, to post what happens:
//! a repository's, and what every such room is made with.

use alloc::format;
use alloc::string::String;

use serde_json::{json, Value};

use super::{ChatError, Encoded as _, Service};

/// A repository a room is made for.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(build)]
pub struct RepoRoom {
    /// The room's name.
    name: String,
    /// The repository's page, for the topic.
    url: String,
    /// Anyone may join, from any box.
    public: bool,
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
mod tests;
