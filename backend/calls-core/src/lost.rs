//! A member whose connection went quiet, and how long their place is kept.

use core::time::Duration;

use crate::moment::Moment;

/// Since when a member is out of reach, while they are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lost<Now>(Option<Now>);

impl<Now> Default for Lost<Now> {
    fn default() -> Self {
        Lost(None)
    }
}

impl<Now: Moment> Lost<Now> {
    /// str0m calls an ICE-lite pair lost after 15 s without a binding
    /// request. A browser gives up after 30 s without an answer, so the SFU
    /// waits the other 15 for a laptop that changed networks or stalled.
    #[must_use]
    pub const fn grace() -> Duration {
        Duration::from_secs(15)
    }

    /// The connection went quiet. Hearing it again does not start the
    /// grace over.
    pub fn quiet(&mut self, now: Now) {
        self.0.get_or_insert(now);
    }

    /// The page answered again.
    pub fn back(&mut self) {
        self.0 = None;
    }

    /// When to look at the member next, who has nothing to do until `due`:
    /// then, or when the grace ends. None once it has ended. `clock` is read
    /// only for a member who is lost.
    pub fn next_look(&self, due: Now, clock: impl FnOnce() -> Now) -> Option<Now> {
        let Some(since) = self.0 else {
            return Some(due);
        };
        let end = since + Self::grace();
        (clock() < end).then(|| due.min(end))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A second of the test's clock.
    struct At;

    impl At {
        fn sec(n: u64) -> Duration {
            Duration::from_secs(n)
        }
    }

    #[test]
    fn a_member_in_reach_is_looked_at_when_due() {
        let lost = Lost::default();
        let clock = || unreachable!("nobody is lost");
        assert_eq!(lost.next_look(At::sec(500), clock), Some(At::sec(500)));
    }

    #[test]
    fn a_lost_member_is_kept_until_the_grace_ends() {
        let mut lost = Lost::default();
        lost.quiet(At::sec(100));
        let look = |due, now| lost.next_look(At::sec(due), || At::sec(now));
        assert_eq!(look(101, 100), Some(At::sec(101)));
        assert_eq!(look(200, 114), Some(At::sec(115)));
        assert_eq!(look(200, 115), None);
    }

    #[test]
    fn a_second_silence_does_not_start_the_grace_over() {
        let mut lost = Lost::default();
        lost.quiet(At::sec(100));
        lost.quiet(At::sec(110));
        assert_eq!(lost.next_look(At::sec(200), || At::sec(115)), None);
    }

    #[test]
    fn a_member_who_came_back_has_the_whole_grace_again() {
        let mut lost = Lost::default();
        lost.quiet(At::sec(100));
        lost.back();
        lost.quiet(At::sec(120));
        let look = lost.next_look(At::sec(200), || At::sec(130));
        assert_eq!(look, Some(At::sec(135)));
    }
}
