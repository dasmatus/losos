//! One question to the registry per path, however many clients ask it.

use tokio::sync::{Mutex, MutexGuard};

/// Locks shared out over the store hashes: requests for one hash take
/// turns, and the second finds the first one's answer.
pub(crate) struct Turns {
    locks: Vec<Mutex<()>>,
}

impl Turns {
    pub(crate) fn new(count: usize) -> Turns {
        Turns {
            locks: (0..count.max(1)).map(|_place| Mutex::new(())).collect(),
        }
    }

    pub(crate) async fn take(&self, hash: &str) -> MutexGuard<'_, ()> {
        let sum = hash.bytes().fold(0usize, |sum, digit| {
            sum.wrapping_mul(31).wrapping_add(usize::from(digit))
        });
        self.locks[sum % self.locks.len()].lock().await
    }
}
