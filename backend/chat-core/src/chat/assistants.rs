//! LosOS Tag's assistants as Matrix users of their own: each syncs the
//! rooms it is in and leaves those it cannot read.

use alloc::format;
use alloc::string::{String, ToString};

use serde_json::{json, Value};

use super::{ChatError, Encoded as _, Service};

impl Service<'_> {
    /// Wait up to 15 s for news in the assistant's rooms (everything they
    /// hold now, without `since`), with where the next pull goes on.
    ///
    /// # Errors
    /// When the homeserver cannot be asked, refuses, or names no next pull.
    pub fn assistant_sync(
        &self,
        name: &str,
        since: Option<&str>,
    ) -> Result<(String, Value), ChatError> {
        let filter = json!({
            "presence": { "types": [] },
            "account_data": { "types": [] },
            "room": {
                "ephemeral": { "types": [] },
                "account_data": { "types": [] },
                "state": { "types": ["m.room.member", "m.room.encryption"] },
                "timeline": {
                    "limit": 50,
                    "types": ["m.room.message", "m.room.member", "m.room.encryption"],
                },
            },
        });
        let go_on = since.map_or_default(|since| format!("&since={}", since.encoded()));
        let path = format!(
            "/_matrix/client/v3/sync?set_presence=offline&timeout=15000&filter={}{go_on}",
            filter.to_string().encoded()
        );
        let answer = self.call_as(&self.user_id(name), "GET", &path, None)?;
        let answer = answer.accepted()?;
        let Some(next) = answer.text("next_batch").map(str::to_string) else {
            return Err(ChatError::odd("the sync answer names no next_batch"));
        };
        Ok((next, answer.into_body()))
    }

    /// Leave a room, or turn down its invitation, saying why.
    ///
    /// # Errors
    /// When the homeserver cannot be asked or refuses it.
    pub fn assistant_leave(&self, name: &str, room: &str, reason: &str) -> Result<(), ChatError> {
        let path = format!("/_matrix/client/v3/rooms/{}/leave", room.encoded());
        let why = json!({ "reason": reason });
        let left = self.call_as(&self.user_id(name), "POST", &path, Some(&why))?;
        left.accepted().map(|_| ())
    }
}

#[cfg(test)]
mod tests;
