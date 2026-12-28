//! How long a box waits before it gives a stopped Swarm its key again.

use alloc::string::{String, ToString as _};
use core::time::Duration;

/// The count of restarts that did not help, one after another.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tries(u32);

impl Tries {
    /// The count out of the text it is kept as; none when that is no number.
    #[must_use]
    pub fn read(text: &str) -> Self {
        Self(text.trim().parse().unwrap_or_default())
    }

    /// The text to keep once one more restart is counted.
    #[must_use]
    pub fn counted(self) -> String {
        self.0.saturating_add(1).to_string()
    }

    /// The wait after this many restarts: none after the first, then half a
    /// minute, doubling up to ten minutes.
    #[must_use]
    pub fn wait(self) -> Duration {
        let doubled = match self.0.checked_sub(2) {
            None => 0,
            Some(more) => 30 << more.min(5),
        };
        Duration::from_secs(doubled.min(600))
    }

    /// Whether the wait is over, this long after the last restart.
    #[must_use]
    pub fn is_due(self, since: Duration) -> bool {
        since >= self.wait()
    }
}

#[cfg(test)]
mod tests;
