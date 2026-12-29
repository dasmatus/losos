//! Bounded concurrent pulls: a small host answers a miss when saturated
//! instead of piling up registry connections until it is killed.

use std::{
    sync::{Condvar, Mutex},
    time::{Duration, Instant},
};

/// A counting semaphore with a waiting deadline.
pub(crate) struct PullSlots {
    available: Mutex<usize>,
    drained: Condvar,
}

impl PullSlots {
    pub(crate) fn new(capacity: usize) -> PullSlots {
        PullSlots {
            available: Mutex::new(capacity.max(1)),
            drained: Condvar::new(),
        }
    }

    /// Takes a slot, waiting at most `wait`. False when saturated.
    pub(crate) fn acquire_timeout(&self, wait: Duration) -> bool {
        let deadline = Instant::now() + wait;
        let mut available = self.lock_available();
        loop {
            if *available > 0 {
                *available -= 1;
                return true;
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return false;
            }
            let waited = self
                .drained
                .wait_timeout(available, remaining)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            available = waited.0;
            if waited.1.timed_out() && *available == 0 {
                return false;
            }
        }
    }

    /// Returns one slot to the pool.
    pub(crate) fn release(&self) {
        let mut available = self.lock_available();
        *available += 1;
        self.drained.notify_one();
    }

    fn lock_available(&self) -> std::sync::MutexGuard<'_, usize> {
        self.available
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}
