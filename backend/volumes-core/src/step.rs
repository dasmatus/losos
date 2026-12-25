//! Whether a copy has every commit. Its writer decides; anyone may look,
//! also while a flush that waits for a majority holds the writer.

use alloc::sync::Arc;
use core::sync::atomic::{AtomicBool, Ordering};

/// Whether one copy is in step; clones share it.
#[derive(Debug, Clone, Default)]
pub struct Step(Arc<AtomicBool>);

impl Step {
    #[must_use]
    pub fn get(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }

    pub fn set(&self, in_step: bool) {
        self.0.store(in_step, Ordering::Release);
    }
}
