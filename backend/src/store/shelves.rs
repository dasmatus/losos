//! The catalogue sources the box has read, kept in memory. A request never
//! waits for the internet: it gets what is kept, and a thread of its own
//! reads whatever is missing or old. One read of a source runs at a time.

use std::collections::BTreeMap;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use super::shelf::Shelf;
use super::{StoreItem, Wire};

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
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Shown {
    /// The rows of the last read that worked, or nothing before the first.
    pub items: Option<Vec<StoreItem>>,
    /// The last read failed.
    pub failed: bool,
    /// A read is under way.
    pub reading: bool,
    /// The read has run long enough that a page should show something else.
    pub slow: bool,
}

/// The state of one shelf between requests.
#[derive(Debug, Clone, Default)]
struct Kept {
    items: Option<Vec<StoreItem>>,
    failed: bool,
    ended: Option<Instant>,
    reading: Option<Instant>,
}

impl Kept {
    /// A read that has neither ended nor run for minutes. `curl` has its own
    /// limits, so one that old lost its thread and must not block the next.
    fn is_reading(&self, now: Instant) -> bool {
        self.reading
            .is_some_and(|since| now.duration_since(since) < Duration::from_mins(5))
    }

    /// Whether to read the shelf now: never read, six hours old, or failed
    /// ten minutes ago (at once when the person asks again).
    fn is_due(&self, now: Instant, look: Look) -> bool {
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
        now.duration_since(ended) >= rest
    }

    fn shown(&self, now: Instant) -> Shown {
        let reading = self.is_reading(now);
        Shown {
            items: self.items.clone(),
            failed: self.failed,
            reading,
            slow: reading
                && self
                    .reading
                    .is_some_and(|since| now.duration_since(since) >= Duration::from_secs(3)),
        }
    }
}

/// Every shelf this process has read. Clones of the backend share one.
#[derive(Debug, Default)]
pub struct Shelves {
    kept: Mutex<BTreeMap<Shelf, Kept>>,
    ended: Condvar,
}

impl Shelves {
    fn lock(&self) -> MutexGuard<'_, BTreeMap<Shelf, Kept>> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// What `wanted` holds, starting a read over `wire` when it is due.
    pub fn look<W: Wire + Send + 'static>(
        self: &Arc<Self>,
        wanted: &Shelf,
        look: Look,
        wire: W,
    ) -> Shown {
        let now = Instant::now();
        let mut kept = self.lock();
        let due = kept.get(wanted).is_none_or(|state| state.is_due(now, look));
        if due {
            Self::make_room(&mut kept);
            kept.entry(wanted.clone()).or_default().reading = Some(now);
            self.read_aside(wanted.clone(), wire);
        }
        if look == Look::Wait {
            let still = |kept: &mut BTreeMap<Shelf, Kept>| {
                kept.get(wanted)
                    .is_some_and(|state| state.is_reading(Instant::now()))
            };
            kept = self
                .ended
                .wait_timeout_while(kept, Duration::from_secs(5), still)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
        kept.get(wanted)
            .map(|state| state.shown(Instant::now()))
            .unwrap_or_default()
    }

    /// A kept row by its id, whichever shelf it is on: a skill from a
    /// repository someone added installs like any other.
    #[must_use]
    pub fn find(&self, id: &str) -> Option<StoreItem> {
        self.lock()
            .values()
            .filter_map(|state| state.items.as_ref())
            .flatten()
            .find(|item| item.id == id)
            .cloned()
    }

    /// Read a shelf on a thread of its own and keep what came back. A failed
    /// read keeps the rows of the one before.
    fn read_aside<W: Wire + Send + 'static>(self: &Arc<Self>, wanted: Shelf, mut wire: W) {
        let shelves = Arc::clone(self);
        std::thread::spawn(move || {
            let read = wanted.read(&mut wire);
            let mut kept = shelves.lock();
            let state = kept.entry(wanted.clone()).or_default();
            state.reading = None;
            state.ended = Some(Instant::now());
            state.failed = read.is_err();
            match read {
                Ok(items) => state.items = Some(items),
                Err(error) => {
                    tracing::info!(%error, source = wanted.source(), "a store source did not answer");
                }
            }
            drop(kept);
            shelves.ended.notify_all();
        });
    }

    /// Repositories people add come from the request, so what is kept is
    /// bounded: past 48 shelves the one read longest ago goes.
    fn make_room(kept: &mut BTreeMap<Shelf, Kept>) {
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

#[cfg(test)]
mod tests;
