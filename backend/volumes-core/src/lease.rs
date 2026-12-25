//! Who a mounted volume's copies are promised to.

use alloc::sync::Arc;
use core::sync::atomic::{AtomicU32, Ordering};

use crate::message::Holder;

/// Who writes the volume and since which epoch. Clones share it, so what
/// keeps the lease has a new epoch as soon as the writer moves to it.
#[derive(Debug, Clone)]
pub struct Claim(Arc<Shared>);

#[derive(Debug)]
struct Shared {
    /// As it was at the start: only the epoch ever changes.
    first: Holder,
    epoch: AtomicU32,
}

impl Claim {
    #[must_use]
    pub fn new(holder: Holder) -> Self {
        let epoch = AtomicU32::new(holder.epoch());
        Self(Arc::new(Shared {
            first: holder,
            epoch,
        }))
    }

    #[must_use]
    pub fn get(&self) -> Holder {
        let mut holder = self.0.first.clone();
        holder.set_epoch(self.0.epoch.load(Ordering::Acquire));
        holder
    }

    /// Move to `epoch`, before any copy is asked to promise it.
    pub(crate) fn raise(&self, epoch: u32) {
        self.0.epoch.store(epoch, Ordering::Release);
    }
}
