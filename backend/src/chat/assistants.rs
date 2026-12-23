//! LosOS Tag's assistants as Matrix users of their own: each syncs the
//! rooms it is in and leaves those it cannot read, through the application
//! service, which speaks for every user of this server.

use serde_json::{json, Value};

use super::{encode, Chat, ChatError};

impl Chat {
    /// Wait up to 15 s for news in the rooms of the assistant `localpart`,
    /// and return it with where the next pull goes on. Without `since`,
    /// everything those rooms hold now.
    pub(crate) fn assistant_sync(
        &self,
        localpart: &str,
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
        let go_on = since.map_or_default(|since| format!("&since={}", encode(since)));
        let body = self.assistant_call(
            localpart,
            "GET",
            &format!(
                "/_matrix/client/v3/sync?set_presence=offline&timeout=15000&filter={}{go_on}",
                encode(&filter.to_string())
            ),
            None,
        )?;
        let next = body.get("next_batch").and_then(Value::as_str);
        let next = next.map(str::to_string).ok_or(ChatError::Homeserver {
            status: 200,
            errcode: "the sync answer names no next_batch".to_string(),
        })?;
        Ok((next, body))
    }

    /// Leave a room, or turn down its invitation, saying why.
    pub(crate) fn assistant_leave(
        &self,
        localpart: &str,
        room: &str,
        reason: &str,
    ) -> Result<(), ChatError> {
        self.assistant_call(
            localpart,
            "POST",
            &format!("/_matrix/client/v3/rooms/{}/leave?", encode(room)),
            Some(&json!({ "reason": reason })),
        )
        .map(|_| ())
    }

    /// One client API call as the assistant. `path` carries its `?`.
    fn assistant_call(
        &self,
        localpart: &str,
        method: &str,
        path: &str,
        body: Option<&Value>,
    ) -> Result<Value, ChatError> {
        let inner = self.inner()?;
        let user = encode(&self.user_id(localpart)?);
        let answer = inner.homeserver.call(
            method,
            &format!("{path}&user_id={user}"),
            &inner.as_token()?,
            body,
        )?;
        if answer.status != 200 {
            return Err(ChatError::Homeserver {
                status: answer.status,
                errcode: answer.errcode(),
            });
        }
        Ok(answer.body)
    }
}
