//! A keychain that lasts as long as the program, for tests.

use super::MemoryKeychain;

impl MemoryKeychain {
    #[must_use]
    pub fn new() -> MemoryKeychain {
        MemoryKeychain::default()
    }

    /// # Panics
    /// When the lock is poisoned.
    pub fn len(&self) -> usize {
        self.items.lock().unwrap().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
