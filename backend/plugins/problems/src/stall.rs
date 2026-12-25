//! A box that stood still: its virtual machine was paused, or its host slept.
//! systemd's watchdog clock may run on meanwhile, so afterwards a healthy
//! service can be past its limit before it had a turn, and systemd ends it.
//! The scan runs once a minute, so a longer gap between two shows the pause.

use losos_plugin::{Cache, Clock};
use serde::{Deserialize, Serialize};

/// Spans of time in seconds.
#[derive(Debug, Clone, Copy)]
enum Span {
    /// The least time between two scans that says the box stood still.
    /// systemd's own services report every 90 s against a limit of 180 s,
    /// so no shorter pause can end one of them.
    Pause,
    /// How long after the pause systemd may still be ending services.
    Aftermath,
}

impl Span {
    fn secs(self) -> u64 {
        match self {
            Span::Pause => 90,
            Span::Aftermath => 60,
        }
    }
}

/// The last scan before the box stood still and the first one after.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get(to))]
pub struct Stall {
    from: u64,
    to: u64,
}

impl Stall {
    /// The pause between a scan at `last` and the next one at `now`, if
    /// they are too far apart for a box that kept running.
    #[must_use]
    pub fn between(last: u64, now: u64) -> Option<Stall> {
        (now.saturating_sub(last) >= Span::Pause.secs()).then_some(Stall {
            from: last,
            to: now,
        })
    }

    /// Whether something at `at` happened in the pause or right after it.
    #[must_use]
    pub fn covers(self, at: u64) -> bool {
        (self.from..=self.to + Span::Aftermath.secs()).contains(&at)
    }

    /// Notes that a scan starts now and answers the latest pause. Both live
    /// in lososd's memory: a restart of the box or of lososd is no pause.
    #[must_use]
    pub fn noticed() -> Option<Stall> {
        let now = Clock::now();
        let last: Option<u64> = Cache::get_json("scanned");
        Cache::set_json("scanned", &now, 0);
        if let Some(stall) = last.and_then(|last| Stall::between(last, now)) {
            Cache::set_json("stall", &stall, 0);
        }
        Cache::get_json("stall")
    }
}

#[cfg(test)]
mod tests;
