//! The catalogue sources the box has read, kept in memory. A request never
//! waits for the internet: it gets what is kept, and a thread of its own
//! reads whatever is missing or old. One read of a source runs at a time.

use std::collections::BTreeMap;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use super::{Kept, Look, OnBox, Shelf, Shown, StoreItem, Wire};

/// Every shelf this process has read. Clones of the backend share one.
#[derive(Debug)]
pub struct Shelves {
    kept: Mutex<BTreeMap<Shelf, Kept>>,
    ended: Condvar,
    /// What the moments in [`Kept`] are counted from.
    started: Instant,
}

impl Default for Shelves {
    fn default() -> Self {
        Self {
            kept: Mutex::default(),
            ended: Condvar::new(),
            started: Instant::now(),
        }
    }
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
        let now = self.started.elapsed();
        let mut kept = self.lock();
        let due = kept.get(wanted).is_none_or(|state| state.is_due(now, look));
        if due {
            Kept::make_room(&mut kept);
            kept.entry(wanted.clone())
                .or_default()
                .set_reading(Some(now));
            self.read_aside(wanted.clone(), wire);
        }
        if look == Look::Wait {
            let still = |kept: &mut BTreeMap<Shelf, Kept>| {
                kept.get(wanted)
                    .is_some_and(|state| state.is_reading(self.started.elapsed()))
            };
            kept = self
                .ended
                .wait_timeout_while(kept, Duration::from_secs(5), still)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
        kept.get(wanted)
            .map(|state| state.shown(self.started.elapsed()))
            .unwrap_or_default()
    }

    /// A kept row by its id, whichever shelf it is on: a skill from a
    /// repository someone added installs like any other.
    #[must_use]
    pub fn find(&self, id: &str) -> Option<StoreItem> {
        self.lock()
            .values()
            .filter_map(|state| state.items().as_ref())
            .flatten()
            .find(|item| *item.id() == id)
            .cloned()
    }

    /// Read a shelf on a thread of its own and keep what came back. A failed
    /// read keeps the rows of the one before.
    fn read_aside<W: Wire + Send + 'static>(self: &Arc<Self>, wanted: Shelf, mut wire: W) {
        let shelves = Arc::clone(self);
        std::thread::spawn(move || {
            let read = wanted.read(&mut wire, &OnBox::skill_rules());
            if let Err(error) = &read {
                tracing::info!(%error, source = wanted.source(), "a store source did not answer");
            }
            let mut kept = shelves.lock();
            kept.entry(wanted)
                .or_default()
                .end(shelves.started.elapsed(), read.ok());
            drop(kept);
            shelves.ended.notify_all();
        });
    }
}

#[cfg(test)]
mod tests;
