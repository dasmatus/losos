//! Whether a copy has every commit. Its writer decides; anyone may look,
//! also while a flush that waits for a majority holds the writer.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// Whether one copy is in step; clones share it.
#[derive(Debug, Clone, Default)]
pub(crate) struct Step(Arc<AtomicBool>);

impl Step {
    pub(crate) fn get(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }

    pub(crate) fn set(&self, in_step: bool) {
        self.0.store(in_step, Ordering::Release);
    }
}
