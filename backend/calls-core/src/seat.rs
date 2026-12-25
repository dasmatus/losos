//! A connection's place in a call, and whose media reaches it.

use crate::ids::{CallId, ParticipantId};

/// One connection to the SFU and the call it is in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seat {
    pub pid: ParticipantId,
    pub call: CallId,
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
mod tests {
    use super::*;

    #[test]
    fn media_stays_in_its_call_and_never_comes_back() {
        let seat = |pid, call: &str| Seat {
            pid,
            call: CallId(call.into()),
        };
        let (eva, jan, other) = (seat(1, "a"), seat(2, "a"), seat(3, "b"));
        assert!(eva.hears(&jan) && jan.hears(&eva));
        assert!(!eva.hears(&eva));
        assert!(!eva.hears(&other) && !other.hears(&eva));
    }
}
