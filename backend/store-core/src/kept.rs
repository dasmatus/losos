//! When a catalogue source is read again, and what is shown meanwhile. A
//! moment here is the time since the process that keeps the shelves started.

use alloc::{collections::BTreeMap, vec::Vec};
use core::time::Duration;

use crate::{Shelf, StoreItem};

/// How a caller looks at a shelf.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    /// What is kept, at once; an old or missing shelf starts a read.
    Now,
    /// The same, and a shelf whose last read failed is read again.
    Again,
    /// Wait a few seconds for a read under way: an install names one item.
    Wait,
}

/// What a shelf has to show at this moment.
#[derive(Debug, Clone, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, with(items, failed), take(items))]
pub struct Shown {
    /// The rows of the last read that worked, or nothing before the first.
    items: Option<Vec<StoreItem>>,
    /// The last read failed.
    failed: bool,
    /// A read is under way.
    reading: bool,
    /// The read has run long enough that a page should show something else.
    slow: bool,
}

/// The state of one shelf between requests.
#[derive(Debug, Clone, Default, losos_fields::Fields)]
#[fields(get(items), set(ended, reading), with(failed, ended, reading))]
pub struct Kept {
    items: Option<Vec<StoreItem>>,
    failed: bool,
    ended: Option<Duration>,
    reading: Option<Duration>,
}

impl Kept {
    /// A read that has neither ended nor run for minutes. A read has limits
    /// of its own, so one that old lost its thread and must not block the
    /// next.
    #[must_use]
    pub fn is_reading(&self, now: Duration) -> bool {
        self.reading
            .is_some_and(|since| now.saturating_sub(since) < Duration::from_mins(5))
    }

    /// Whether to read the shelf now: never read, six hours old, or failed
    /// ten minutes ago (at once when the person asks again).
    #[must_use]
    pub fn is_due(&self, now: Duration, look: Look) -> bool {
        if self.is_reading(now) {
            return false;
        }
        let Some(ended) = self.ended else {
            return true;
        };
        let rest = match (self.failed, look) {
            (true, Look::Again) => Duration::ZERO,
            (true, Look::Now | Look::Wait) => Duration::from_mins(10),
            (false, _) => Duration::from_hours(6),
        };
        now.saturating_sub(ended) >= rest
    }

    /// What the shelf has to show now.
    #[must_use]
    pub fn shown(&self, now: Duration) -> Shown {
        let reading = self.is_reading(now);
        Shown {
            items: self.items.clone(),
            failed: self.failed,
            reading,
            slow: reading
                && self
                    .reading
                    .is_some_and(|since| now.saturating_sub(since) >= Duration::from_secs(3)),
        }
    }

    /// Take in a read that ended `now`. A failed one gives no rows, and the
    /// rows of the one before stay.
    pub fn end(&mut self, now: Duration, items: Option<Vec<StoreItem>>) {
        self.reading = None;
        self.ended = Some(now);
        self.failed = items.is_none();
        if items.is_some() {
            self.items = items;
        }
    }

    /// Repositories people add come from the request, so what is kept is
    /// bounded: past 48 shelves the one read longest ago goes.
    pub fn make_room(kept: &mut BTreeMap<Shelf, Self>) {
        while kept.len() >= 48 {
            let oldest = kept
                .iter()
                .filter(|(shelf, state)| {
                    matches!(shelf, Shelf::Skills(_)) && state.reading.is_none()
                })
                .min_by_key(|(_, state)| state.ended)
                .map(|(shelf, _)| shelf.clone());
            let Some(oldest) = oldest else {
                return;
            };
            kept.remove(&oldest);
        }
    }
}
