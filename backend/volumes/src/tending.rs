//! Looking after a mounted volume's copies: bringing them back into step
//! beside its reads and writes.

use std::time::Duration;

use futures_util::future::join_all;
use losos_volumes_core::clock::Clock as _;
use losos_volumes_core::copying::Copying;

use crate::link::Link;
use crate::message::Request;
use crate::writer::Writer;

impl<Port: Link> Writer<Port> {
    /// Return once no majority has been in step for half a minute.
    pub async fn stalled(&self) {
        let mut waited = 0;
        while waited < 30 {
            Port::Clock::rest(Duration::from_secs(1)).await;
            let enough = self.in_step().len() * 2 > self.steps().len();
            waited = if enough { 0 } else { waited + 1 };
        }
    }

    /// Bring copies back into step, and put out those that no longer take
    /// this writer. Called every few seconds. A box that stays silent is waited
    /// for beside the volume's own reads and writes, never before them.
    pub async fn tend(&self) {
        if self.is_over() {
            return;
        }
        let (kept, out) = {
            let inner = self.inner().read().await;
            let volume = inner.claim().get();
            let kept = inner.tell(&Request::Renew { volume }).await;
            (kept, inner.out_of_step())
        };
        let find = |name: String| Request::Find { name };
        let looks = out.into_iter().map(|(place, port, name)| async move {
            port.ask_soon(find(name)).await.ok().map(|_| place)
        });
        let back: Vec<usize> = join_all(looks).await.into_iter().flatten().collect();
        let behind = {
            let mut inner = self.inner().write().await;
            for (slot, kept) in inner.slots().iter().zip(kept) {
                if !kept {
                    slot.in_step().set(false);
                }
            }
            inner.rejoin(&back).await
        };
        for place in behind {
            self.catch_up_beside(place).await;
        }
    }

    /// Bring the copy at `place` back while the volume stays in use; only
    /// the last few blocks are copied with the writer held still.
    async fn catch_up_beside(&self, place: usize) {
        let (ports, volume, turn) = {
            let inner = self.inner().read().await;
            (inner.copying(place), inner.claim().get(), inner.turn())
        };
        let begun = match ports {
            Ok(ports) => Copying::begin(ports, volume, turn).await,
            Err(error) => Err(error),
        };
        let inner = self.inner().write().await;
        inner.finish_beside(place, begun).await;
    }
}
