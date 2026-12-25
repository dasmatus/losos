//! Who is in a room, read from the homeserver's answers.
//!
//! The SFU asks the box's homeserver with the person's own access token:
//! whose it is, and who has joined the room. The call's invited list is
//! that answer, never a list the page wrote.

use alloc::collections::BTreeSet;

use serde_json::Value;

use crate::ids::UserId;
use crate::refusal::Refusal;

/// One answer of the homeserver.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub struct Answer<'a> {
    status: u16,
    body: &'a Value,
}

impl Answer<'_> {
    /// Whether `token` is safe to put in a request's header.
    #[must_use]
    pub fn token_ok(token: &str) -> bool {
        !token.is_empty() && token.len() <= 512 && token.bytes().all(|byte| byte.is_ascii_graphic())
    }

    /// Read `whoami`: the token that asked must be `user`'s.
    /// # Errors
    /// When it is someone else's, or nobody's.
    pub fn is_from(&self, user: &UserId) -> Result<(), Refusal> {
        let whose = self.body.get("user_id").and_then(Value::as_str);
        if self.status != 200 || whose != Some(user.as_str()) {
            return Err(Refusal::Unauthenticated);
        }
        Ok(())
    }

    /// Read `joined_members`: the people of a room `user` is in.
    /// # Errors
    /// When `user` is not in it, or the homeserver did not say.
    pub fn members(&self, user: &UserId) -> Result<BTreeSet<UserId>, Refusal> {
        match self.status {
            200 => {}
            403 | 404 => return Err(Refusal::NotInRoom),
            _ => return Err(Refusal::HomeserverDown),
        }
        let joined = self.body.get("joined").and_then(Value::as_object);
        let members: BTreeSet<UserId> = joined.map_or_default(|joined| {
            joined
                .keys()
                .filter_map(|id| UserId::parse(id).ok())
                .collect()
        });
        if members.contains(user) {
            Ok(members)
        } else {
            Err(Refusal::NotInRoom)
        }
    }
}

#[cfg(test)]
mod tests;
