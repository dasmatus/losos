//! The rooms a person of this box has joined, as the homeserver says: what
//! LosOS Tag lets a person read of the rooms it overhears.

use alloc::collections::BTreeSet;
use alloc::string::{String, ToString};

use serde_json::Value;

use super::{ChatError, Service};

impl Service<'_> {
    /// The rooms `name` has joined, asked as them. An error means none: a
    /// reader is never given a room the homeserver did not name.
    ///
    /// # Errors
    /// When the homeserver cannot be asked or refuses it.
    pub fn joined_rooms(&self, name: &str) -> Result<BTreeSet<String>, ChatError> {
        let path = "/_matrix/client/v3/joined_rooms";
        let answer = self.call_as(&self.user_id(name), "GET", path, None)?;
        let answer = answer.accepted()?;
        let rooms = answer.body().get("joined_rooms").and_then(Value::as_array);
        Ok(rooms
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_string)
            .collect())
    }
}
