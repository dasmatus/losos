//! When each step of the install started and when it ended, in time since
//! the installer started.

use alloc::vec;
use alloc::vec::Vec;
use core::time::Duration;

#[derive(Debug, Clone, Default)]
pub(super) struct Clock {
    /// The start of each step reached so far.
    steps: Vec<Duration>,
    ended: Option<Duration>,
}

impl Clock {
    /// A new plan: its first step starts now.
    pub(super) fn plan(&mut self, now: Duration) {
        self.steps = vec![now];
        self.ended = None;
    }

    /// The install is at step `index`.
    pub(super) fn reach(&mut self, index: usize, now: Duration) {
        while self.steps.len() <= index {
            self.steps.push(now);
        }
    }

    pub(super) fn end(&mut self, now: Duration) {
        self.ended = Some(now);
    }

    /// Seconds since the installer started, up to its end.
    pub(super) fn elapsed(&self, now: Duration) -> u64 {
        self.ended.unwrap_or(now).as_secs()
    }

    /// Seconds step `index` took, or has taken so far; none before it starts.
    pub(super) fn step(&self, index: usize, now: Duration) -> Option<u64> {
        let start = *self.steps.get(index)?;
        let end = self
            .steps
            .get(index + 1)
            .copied()
            .unwrap_or_else(|| self.ended.unwrap_or(now));
        Some(end.saturating_sub(start).as_secs())
    }
}
