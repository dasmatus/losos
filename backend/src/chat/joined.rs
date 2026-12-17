//! The rooms a person of this box has joined, as the homeserver says: what
//! LosOS Tag lets a person read of the rooms it overhears.

use std::collections::BTreeSet;

use serde_json::Value;

use super::{encode, Chat, ChatError};

impl Chat {
    /// The rooms `name` has joined, asked as them through the application
    /// service. An error means none: a reader is never given a room the
    /// homeserver did not name.
    pub(crate) fn joined_rooms(&self, name: &str) -> Result<BTreeSet<String>, ChatError> {
        let inner = self.inner()?;
        let token = inner.as_token()?;
        let user_id = self.user_id(name)?;
        let answer = inner.homeserver.call(
            "GET",
            &format!(
                "/_matrix/client/v3/joined_rooms?user_id={}",
                encode(&user_id)
            ),
            &token,
            None,
        )?;
        if answer.status != 200 {
            return Err(ChatError::Homeserver {
                status: answer.status,
                errcode: answer.errcode(),
            });
        }
        Ok(answer
            .body
            .get("joined_rooms")
            .and_then(Value::as_array)
            .map(|rooms| {
                rooms
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default())
    }
}
