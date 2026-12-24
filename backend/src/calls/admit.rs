//! Who may start a call on this box's SFU, and who may join one.
//!
//! Pure bookkeeping, no sockets: the SFU loop owns one [`Calls`] and asks it
//! before it builds a peer connection. A call is started by a person of this
//! box (their Matrix id is on this box's homeserver), from a chat room, with
//! the room's members listed; only a listed person gets in. The SFU never
//! learns more than that: the media keys travel between the browsers over
//! Olm, never through here.

use crate::room_id::RoomId;
use losos_calls_core::calls;
pub use losos_calls_core::ids::{CallId, ParticipantId, UserId};
pub use losos_calls_core::member::{Guest, Member};
pub use losos_calls_core::refusal::Refusal;
use std::time::Instant;

pub type Call = calls::Call<Instant>;
pub type Calls = calls::Calls<Instant>;

/// Makes the book of calls the SFU loop keeps.
pub(crate) struct Book;

impl Book {
    /// `server_name` is this box's homeserver: only its people start calls.
    pub(crate) fn on(server_name: &str) -> Calls {
        Calls::new(server_name, |room| RoomId::parse(room).is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn a_call_needs_a_real_room() {
        let mut calls = Book::on("b");
        let mut start = |room: &str| {
            let (id, eva) = (CallId("0".repeat(32)), UserId::parse("@eva:b").unwrap());
            calls.create(id, eva, room, BTreeSet::new(), true, Instant::now())
        };
        assert_eq!(start("#alias:b"), Err(Refusal::BadRoom));
        assert_eq!(start("!short"), Err(Refusal::BadRoom));
        assert!(start("!abc:mattbox.home.arpa").is_ok());
    }
}
