//! How a call introduces itself on the pages it rings, and whether it does.
//!
//! In a chat of two every call rings. In a larger room one rings when its
//! caller may notify the whole room, which is MSC4075's rule and the one
//! LosOS Chat goes by.

use super::super::admit::{Refusal, UserId};
use super::super::rings::Sign;
use super::Synapse;
use crate::chat::Encoded as _;

impl Synapse {
    /// The caller's name and the room's; none when the call does not ring.
    pub(super) fn sign_of(
        &self,
        room: &str,
        caller: &UserId,
        token: &str,
    ) -> Result<Option<Sign>, Refusal> {
        let base = format!("/_matrix/client/v3/rooms/{}", room.encoded());
        let members = self.get(&format!("{base}/joined_members"), token)?;
        let sign = Sign::of_two(members.body(), caller);
        if !Sign::is_group(members.body()) {
            return Ok(Some(sign));
        }
        let state = |kind: &str| self.get(&format!("{base}/state/{kind}"), token);
        let levels = state("m.room.power_levels")?.into_body();
        if !Sign::may_notify(&levels, caller) {
            let made = state("m.room.create?format=event")?.into_body();
            if !Sign::made_by(&made, caller) {
                return Ok(None);
            }
        }
        let named = state("m.room.name")?.into_body();
        Ok(Some(sign.in_room(&named)))
    }
}

#[cfg(test)]
mod tests;
