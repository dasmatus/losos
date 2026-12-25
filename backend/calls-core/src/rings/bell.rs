//! A call that rings, whom it still rings and until when.

use alloc::collections::BTreeSet;

use crate::ids::{CallId, UserId};
use crate::moment::Moment;
use crate::rings_wire::RingInfo;
use crate::sign::Sign;

/// One call that rings, or will once its caller is in it.
#[derive(losos_fields::Fields)]
#[fields(get, set(ringing), edit(ringing), build)]
pub(super) struct Ring<Now> {
    call: CallId,
    sign: Sign,
    /// Whom it still rings; unset until the caller is in the call.
    ringing: Option<Bell<Now>>,
}

/// A ring going on.
#[derive(losos_fields::Fields)]
#[fields(get(people, until), edit(people), build)]
pub(super) struct Bell<Now> {
    people: BTreeSet<UserId>,
    until: Now,
    /// What the pages were told, but for the time left.
    info: RingInfo,
}

impl<Now: Moment> Bell<Now> {
    /// The ring with the time it has left.
    pub(super) fn info(&self, now: Now) -> RingInfo {
        let left = now.until(self.until).as_millis();
        (self.info.clone()).with_left(u64::try_from(left).unwrap_or(u64::MAX))
    }
}
