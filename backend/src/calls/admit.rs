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
mod tests;
