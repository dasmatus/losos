//! A join that failed after Docker stopped waiting for it. Docker answers a
//! join that takes over 20 seconds with a timeout and goes on in the
//! background. When that fails, it says `error` and does not try again: the
//! box stays outside until someone lets it leave.

use super::super::Swarm;
use losos_states::State;
use std::cell::Cell;

/// What became of a join Docker did not finish in time.
#[derive(Debug, Default)]
pub(crate) struct Unfinished {
    joining: Cell<bool>,
    failed_at: Cell<Option<i64>>,
}

impl Unfinished {
    /// Longer than the two minutes Docker waits at most between its own
    /// tries, in case it does try again.
    fn patience_secs() -> i64 {
        180
    }

    /// A join this box asked for came back with an error. Only such a box
    /// has nothing to lose: one that was in its Swarm may hold its data.
    pub(crate) fn join_failed(&self) {
        self.joining.set(true);
        self.failed_at.set(None);
    }

    /// Take note of `swarm` at `now`; whether Docker has given up on the join.
    pub(crate) fn is_overdue(&self, swarm: &Swarm, now: i64) -> bool {
        let Swarm::Other { word } = swarm else {
            self.joining.set(false);
            self.failed_at.set(None);
            return false;
        };
        if !self.joining.get() || *word != State::Error {
            self.failed_at.set(None);
            return false;
        }
        let failed_at = self.failed_at.get().unwrap_or(now);
        self.failed_at.set(Some(failed_at));
        now - failed_at >= Self::patience_secs()
    }
}
