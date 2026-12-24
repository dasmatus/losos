//! When the install and each of its steps started, and when it ended.

use std::time::{Duration, Instant};

pub(super) struct Clock {
    began: Instant,
    /// The start of each step reached so far.
    steps: Vec<Instant>,
    ended: Option<Instant>,
}

impl Clock {
    pub(super) fn new() -> Self {
        Self {
            began: Instant::now(),
            steps: Vec::new(),
            ended: None,
        }
    }

    /// A new plan: its first step starts now.
    pub(super) fn plan(&mut self) {
        self.steps = vec![Instant::now()];
        self.ended = None;
    }

    /// The install is at step `index`.
    pub(super) fn reach(&mut self, index: usize) {
        let now = Instant::now();
        while self.steps.len() <= index {
            self.steps.push(now);
        }
    }

    pub(super) fn end(&mut self) {
        self.ended = Some(Instant::now());
    }

    /// Seconds since the installer started, up to its end.
    pub(super) fn elapsed(&self) -> u64 {
        self.now().duration_since(self.began).as_secs()
    }

    /// Seconds step `index` took, or has taken so far; none before it starts.
    pub(super) fn step(&self, index: usize) -> Option<u64> {
        let start = *self.steps.get(index)?;
        let end = self
            .steps
            .get(index + 1)
            .copied()
            .unwrap_or_else(|| self.now());
        Some(
            end.checked_duration_since(start)
                .unwrap_or(Duration::ZERO)
                .as_secs(),
        )
    }

    fn now(&self) -> Instant {
        self.ended.unwrap_or_else(Instant::now)
    }
}
