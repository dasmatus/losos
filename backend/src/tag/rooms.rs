//! Who is in the rooms LosOS Tag's assistants are in, for every listener
//! thread of lososd. The rules are `losos_ai_core::tag::rooms`'.

use std::sync::{Mutex, MutexGuard, PoisonError};

use losos_ai_core::tag::rooms::Members;
use serde_json::Value;

/// The people and assistants of each room, invited ones included.
#[derive(Default)]
pub struct Rooms {
    inner: Mutex<Members>,
}

impl Rooms {
    pub(super) fn members(&self) -> MutexGuard<'_, Members> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Take in one `m.room.member` event.
    pub(crate) fn seen(&self, room: &str, event: &Value) {
        self.members().seen(room, event);
    }

    /// `user` is in `room` no more.
    pub(crate) fn left(&self, room: &str, user: &str) {
        self.members().left(room, user);
    }

    /// Whether the assistant `localpart` (`tag-<slug>`) is in `room`.
    pub(crate) fn holds(&self, room: &str, localpart: &str) -> bool {
        self.members().holds(room, localpart)
    }

    /// The assistant `sender` is alone with in `room`.
    pub(crate) fn alone_with(&self, room: &str, sender: &str) -> Option<String> {
        self.members().alone_with(room, sender)
    }
}
