//! How much one box's calls may hold, and how long an idle one lasts.

use core::time::Duration;

/// The caps the book of calls keeps.
pub struct Limits;

impl Limits {
    /// Calls one box hosts at once. A mini PC forwards a few calls well; the
    /// cap keeps a runaway client from opening thousands.
    #[must_use]
    pub const fn calls() -> usize {
        32
    }

    /// People in one call. Every sender's frames go to every other member,
    /// so the upstream of the box grows with the square of this.
    #[must_use]
    pub const fn members() -> usize {
        8
    }

    /// People a call may list as invited: a room's members.
    #[must_use]
    pub const fn invited() -> usize {
        100
    }

    /// Guest links one call may have out at once.
    #[must_use]
    pub const fn invites() -> usize {
        16
    }

    /// A guest link opens its call for this long after it was made.
    #[must_use]
    pub const fn invite_lasts() -> Duration {
        Duration::from_hours(12)
    }

    /// A guest's name, as the others see it.
    #[must_use]
    pub const fn guest_name() -> usize {
        40
    }

    /// A call nobody joined is dropped after this.
    #[must_use]
    pub const fn unjoined_lasts() -> Duration {
        Duration::from_secs(120)
    }

    /// A call everyone left is dropped after this, so a reload rejoins it.
    #[must_use]
    pub const fn empty_lasts() -> Duration {
        Duration::from_secs(30)
    }
}
