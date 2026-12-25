//! Keeping a mounted volume's copies promised to its writer, and letting
//! them go. A copy counts its writer as gone once it has not heard from it
//! for the lease, so this waits neither for a catch-up nor for a flush.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use futures_util::future::join_all;

use crate::link::Link;
use crate::message::{Holder, Request};
use crate::writer::Writer;

/// Who writes the volume and since which epoch. Clones share it, so what
/// keeps the lease has a new epoch as soon as the writer moves to it.
#[derive(Debug, Clone)]
pub(crate) struct Claim(Arc<Mutex<Holder>>);

impl Claim {
    pub(crate) fn new(holder: Holder) -> Self {
        Self(Arc::new(Mutex::new(holder)))
    }

    pub(crate) fn get(&self) -> Holder {
        let holder = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        holder.clone()
    }

    /// Move to `epoch`, before any copy is asked to promise it.
    pub(crate) fn raise(&self, epoch: u32) {
        let mut holder = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        holder.epoch = epoch;
    }
}

impl<Port: Link> Writer<Port> {
    /// Keep the lease and the copies, each every `pause`, until the volume
    /// is lost or given up. A catch-up that never ends is dropped then.
    pub async fn keep(&self, pause: Duration) {
        let tending = async {
            loop {
                tokio::time::sleep(pause).await;
                self.tend().await;
            }
        };
        let renewing = async {
            while !self.is_over() {
                tokio::time::sleep(pause).await;
                self.renew().await;
            }
        };
        tokio::select! {
            () = tending => {}
            () = renewing => {}
        }
    }

    /// Tell every copy, in step or not, that its writer is still there. The
    /// answers change nothing here: [`Writer::tend`] judges the copies. One
    /// promised to another box, or to an older epoch, is not held by this.
    pub async fn renew(&self) {
        if self.is_over() {
            return;
        }
        let volume = self.claim.get();
        self.ask_all(&Request::Renew { volume }).await;
    }

    /// Let another box write the volume from now on. Copies out of step are
    /// told too, since their lease is kept as well.
    pub async fn release(&self) {
        self.give_up();
        // A commit still being sent ends first.
        drop(self.inner.read().await);
        let volume = self.claim.get();
        self.ask_all(&Request::Release { volume }).await;
    }

    async fn ask_all(&self, asked: &Request) {
        let asks = self.ports.iter().map(|port| port.ask_soon(asked.clone()));
        join_all(asks).await;
    }
}
