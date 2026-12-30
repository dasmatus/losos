//! The last hour, minute by minute, for the stats page's chart.

use alloc::string::String;
use core::fmt::Write;

#[derive(Clone, Copy, Debug, Default)]
struct Minute {
    requests: u32,
    failed: u32,
}

/// A ring of sixty minutes. Times are seconds since the proxy started.
#[derive(Debug)]
pub struct Minutes {
    ring: [Minute; 60],
    newest: u64,
}

impl Default for Minutes {
    fn default() -> Self {
        Minutes {
            ring: [Minute::default(); 60],
            newest: 0,
        }
    }
}

impl Minutes {
    #[must_use]
    pub fn new() -> Self {
        Minutes::default()
    }

    /// Counts one request in the minute of `now`.
    pub fn add(&mut self, now: u64, failed: bool) {
        self.advance(now);
        let minute = &mut self.ring[Self::place(self.newest)];
        minute.requests = minute.requests.saturating_add(1);
        minute.failed = minute.failed.saturating_add(u32::from(failed));
    }

    /// `[[requests, failed], ...]`, oldest first, the running minute last.
    #[must_use]
    pub fn json(&mut self, now: u64) -> String {
        self.advance(now);
        let mut json = String::from("[");
        for minute in self.newest.saturating_sub(59)..=self.newest {
            let Minute { requests, failed } = self.ring[Self::place(minute)];
            let comma = if json.len() > 1 { "," } else { "" };
            let _ = write!(json, "{comma}[{requests},{failed}]");
        }
        json.push(']');
        json
    }

    /// Empties the minutes that passed without a request.
    fn advance(&mut self, now: u64) {
        let minute = now / 60;
        if minute <= self.newest {
            return;
        }
        for passed in (self.newest + 1).max(minute.saturating_sub(59))..=minute {
            self.ring[Self::place(passed)] = Minute::default();
        }
        self.newest = minute;
    }

    fn place(minute: u64) -> usize {
        usize::try_from(minute % 60).unwrap_or_default()
    }
}
