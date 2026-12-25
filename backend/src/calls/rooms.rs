//! Who is in a room, as the homeserver says: the only list a call takes in.
//!
//! A call is a room's. Starting one, the page hands the SFU the person's own
//! Matrix access token; the SFU asks the box's homeserver whose token it is
//! and who has joined the room, with that token alone. Someone signed in to
//! the box who is not in the room is refused, and the call's invited list
//! is the room's members, never a list the page wrote.

use std::collections::BTreeSet;

use losos_calls_core::rooms::Answer;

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
#[derive(losos_fields::Fields)]
#[fields(new)]
pub struct Synapse {
    homeserver: Box<dyn Homeserver>,
}

impl Synapse {
    fn read(reply: &Reply) -> Answer<'_> {
        Answer::new(reply.status(), reply.body())
    }

    /// One GET with the person's token; a homeserver that does not answer
    /// refuses the call rather than letting anyone in.
    fn get(&self, path: &str, token: &str) -> Result<Reply, Refusal> {
        if !Answer::token_ok(token) {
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
        Self::read(&me).is_from(user)?;
        let path = format!("/_matrix/client/v3/rooms/{}/joined_members", room.encoded());
        let answer = self.get(&path, token)?;
        Self::read(&answer).members(user)
    }

    fn sign(&self, room: &str, user: &UserId, token: &str) -> Result<Option<Sign>, Refusal> {
        self.sign_of(room, user, token)
    }
}

#[cfg(test)]
mod tests;
