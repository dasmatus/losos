//! Who is in a room, as the homeserver says: the only list a call takes in.
//!
//! A call is a room's. Starting one, the page hands the SFU the person's own
//! Matrix access token; the SFU asks the box's homeserver whose token it is
//! and who has joined the room, with that token alone. Someone signed in to
//! the box who is not in the room is refused, and the call's invited list
//! is the room's members, never a list the page wrote.

use std::collections::BTreeSet;

use serde_json::Value;

use super::admit::{Refusal, UserId};
use super::rings::Sign;
use crate::chat::{ChatError, Encoded as _, Homeserver, Reply};

mod sign;

/// The question the SFU asks before it opens a room's call.
pub trait Rooms: Send + Sync {
    /// The people joined to `room`, when `token` is `user`'s and `user` is
    /// one of them.
    /// # Errors
    /// A refusal when the token is not `user`'s or `user` is not joined.
    fn joined(&self, room: &str, user: &UserId, token: &str) -> Result<BTreeSet<UserId>, Refusal>;

    /// How `user`'s call in `room` introduces itself, or none when it does
    /// not ring the room's people.
    /// # Errors
    /// A refusal when the homeserver does not answer.
    fn sign(&self, room: &str, user: &UserId, token: &str) -> Result<Option<Sign>, Refusal>;
}

/// The box's own homeserver on loopback.
pub struct Synapse {
    pub homeserver: Box<dyn Homeserver>,
}

impl Synapse {
    /// One GET with the person's token; a homeserver that does not answer
    /// refuses the call rather than letting anyone in.
    fn get(&self, path: &str, token: &str) -> Result<Reply, Refusal> {
        let safe =
            !token.is_empty() && token.len() <= 512 && token.bytes().all(|b| b.is_ascii_graphic());
        if !safe {
            return Err(Refusal::Unauthenticated);
        }
        self.homeserver
            .call("GET", path, token, None)
            .map_err(|e: ChatError| {
                tracing::warn!("the homeserver did not answer the SFU: {e}");
                Refusal::HomeserverDown
            })
    }
}

impl Rooms for Synapse {
    fn joined(&self, room: &str, user: &UserId, token: &str) -> Result<BTreeSet<UserId>, Refusal> {
        let me = self.get("/_matrix/client/v3/account/whoami", token)?;
        let whose = me.body.get("user_id").and_then(Value::as_str);
        if me.status != 200 || whose != Some(user.as_str()) {
            return Err(Refusal::Unauthenticated);
        }
        let path = format!("/_matrix/client/v3/rooms/{}/joined_members", room.encoded());
        let answer = self.get(&path, token)?;
        match answer.status {
            200 => {}
            403 | 404 => return Err(Refusal::NotInRoom),
            _ => return Err(Refusal::HomeserverDown),
        }
        let members: BTreeSet<UserId> = answer
            .body
            .get("joined")
            .and_then(Value::as_object)
            .map_or_default(|joined| {
                joined
                    .keys()
                    .filter_map(|u| UserId::parse(u).ok())
                    .collect()
            });
        if members.contains(user) {
            Ok(members)
        } else {
            Err(Refusal::NotInRoom)
        }
    }

    fn sign(&self, room: &str, user: &UserId, token: &str) -> Result<Option<Sign>, Refusal> {
        self.sign_of(room, user, token)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// A homeserver with one room, `!r:b`, that Eva and Jan joined.
    struct Home;

    impl Homeserver for Home {
        fn call(
            &self,
            _: &str,
            path: &str,
            token: &str,
            _: Option<&Value>,
        ) -> Result<Reply, ChatError> {
            let user = match token {
                "eva-token" => "@eva:b",
                "jan-token" => "@jan:b",
                "mallory-token" => "@mallory:b",
                "down" => return Err(ChatError::NotUp),
                _ => return Ok(reply(401, json!({ "errcode": "M_UNKNOWN_TOKEN" }))),
            };
            if path == "/_matrix/client/v3/account/whoami" {
                return Ok(reply(200, json!({ "user_id": user })));
            }
            assert_eq!(path, "/_matrix/client/v3/rooms/%21r%3Ab/joined_members");
            if user == "@mallory:b" {
                return Ok(reply(403, json!({ "errcode": "M_FORBIDDEN" })));
            }
            Ok(reply(
                200,
                json!({ "joined": { "@eva:b": {}, "@jan:b": {} } }),
            ))
        }
    }

    fn reply(status: u16, body: Value) -> Reply {
        Reply {
            status,
            headers: Vec::new(),
            body,
        }
    }

    fn synapse() -> Synapse {
        Synapse {
            homeserver: Box::new(Home),
        }
    }

    fn user(s: &str) -> UserId {
        UserId::parse(s).unwrap()
    }

    #[test]
    fn a_member_gets_the_rooms_members() {
        let members = synapse()
            .joined("!r:b", &user("@eva:b"), "eva-token")
            .unwrap();
        assert_eq!(members, BTreeSet::from([user("@eva:b"), user("@jan:b")]));
    }

    #[test]
    fn someone_outside_the_room_is_refused() {
        let asked = synapse().joined("!r:b", &user("@mallory:b"), "mallory-token");
        assert_eq!(asked, Err(Refusal::NotInRoom));
    }

    #[test]
    fn a_token_must_be_the_signed_in_persons() {
        let s = synapse();
        // Mallory signed in, holding Eva's token: not her token.
        assert_eq!(
            s.joined("!r:b", &user("@mallory:b"), "eva-token"),
            Err(Refusal::Unauthenticated)
        );
        assert_eq!(
            s.joined("!r:b", &user("@eva:b"), "nobody"),
            Err(Refusal::Unauthenticated)
        );
        assert_eq!(
            s.joined("!r:b", &user("@eva:b"), ""),
            Err(Refusal::Unauthenticated)
        );
        assert_eq!(
            s.joined("!r:b", &user("@eva:b"), "a\r\nb"),
            Err(Refusal::Unauthenticated)
        );
    }

    #[test]
    fn a_quiet_homeserver_lets_nobody_in() {
        assert_eq!(
            synapse().joined("!r:b", &user("@eva:b"), "down"),
            Err(Refusal::HomeserverDown)
        );
    }
}
