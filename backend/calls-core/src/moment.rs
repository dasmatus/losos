//! A point in time the caller reads from its own clock.

use core::ops::{Add, Sub};
use core::time::Duration;

/// `std::time::Instant` on a box, a `Duration` in the tests.
pub trait Moment: Copy + Ord + Add<Duration, Output = Self> + Sub<Output = Duration> {
    /// How long from here until `end`; nothing once it has passed.
    #[must_use]
    fn until(self, end: Self) -> Duration {
        if end > self {
            end - self
        } else {
            Duration::ZERO
        }
    }
}

impl<Time> Moment for Time where
    Time: Copy + Ord + Add<Duration, Output = Self> + Sub<Output = Duration>
{
}
