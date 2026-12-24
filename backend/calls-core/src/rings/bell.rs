//! A call that rings, whom it still rings and until when.

use alloc::collections::BTreeSet;

use crate::ids::{CallId, UserId};
use crate::moment::Moment;
use crate::rings_wire::RingInfo;
use crate::sign::Sign;

/// One call that rings, or will once its caller is in it.
pub(super) struct Ring<Now> {
    pub(super) call: CallId,
    pub(super) sign: Sign,
    /// Whom it still rings; unset until the caller is in the call.
    pub(super) ringing: Option<Bell<Now>>,
}

/// A ring going on.
pub(super) struct Bell<Now> {
    pub(super) people: BTreeSet<UserId>,
    pub(super) until: Now,
    /// What the pages were told, but for the time left.
    pub(super) info: RingInfo,
}

impl<Now: Moment> Bell<Now> {
    /// The ring with the time it has left.
    pub(super) fn info(&self, now: Now) -> RingInfo {
        let left = now.until(self.until).as_millis();
        RingInfo {
            left: u64::try_from(left).unwrap_or(u64::MAX),
            ..self.info.clone()
        }
    }
}
