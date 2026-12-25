//! A connection's place in a call, and whose media reaches it.

use crate::ids::{CallId, ParticipantId};

/// One connection to the SFU and the call it is in.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, new)]
pub struct Seat {
    pid: ParticipantId,
    call: CallId,
}

impl Seat {
    /// Whether what `other` sends goes to this seat: everyone else in the
    /// same call hears it, and nobody hears themselves.
    #[must_use]
    pub fn hears(&self, other: &Self) -> bool {
        self.pid != other.pid && self.call == other.call
    }
}

#[cfg(test)]
mod tests;
