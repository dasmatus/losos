//! Sending a commit to every copy in step, and looking after the rest.

use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

use futures_util::future::join_all;

use crate::block::Block;
use crate::link::Link;
use crate::message::{Message, Reply, Request};
use crate::writer::{Inner, Lost, Writer};

impl<Port: Link> Inner<Port> {
    /// Ask every copy in step the same thing; one that does not answer
    /// `Done` is out of step. How many did.
    pub(crate) async fn tell(&self, asked: &Request) -> Vec<bool> {
        self.send(&asked.clone().into()).await
    }

    async fn send(&self, asked: &Message<Request>) -> Vec<bool> {
        let asks = self.slots.iter().map(|slot| async {
            if !slot.in_step.get() {
                return false;
            }
            let answer = slot.port.ask_soon(asked.clone()).await;
            let done = matches!(&answer, Ok(answer) if matches!(answer.head, Reply::Done { .. }));
            if !done {
                let said = answer.map(|answer| answer.head);
                let name = slot.port.box_name();
                tracing::warn!("{}: the copy on {name} is out: {said:?}", self.record.name);
            }
            done
        });
        join_all(asks).await
    }

    fn keep(&self, done: &[bool]) {
        for (slot, done) in self.slots.iter().zip(done) {
            slot.in_step.set(*done);
        }
    }

    /// Send what has gathered as one commit, again and again until a
    /// majority has it. Every other request waits meanwhile.
    pub(crate) async fn commit(&mut self) -> Result<(), Lost> {
        let from = self.version;
        let to = from.next(self.claim.get().epoch);
        self.pending = Some(to);
        let blocks: Vec<Block> = std::mem::take(&mut self.dirty)
            .into_iter()
            .map(|(index, data)| Block::new(index, to, data))
            .collect();
        loop {
            let commit = Message {
                head: Request::Commit {
                    volume: self.claim.get(),
                    from,
                    to,
                },
                blocks: blocks.clone(),
            };
            let done = self.send(&commit).await;
            self.keep(&done);
            if self.in_step() >= self.record.majority() {
                self.version = to;
                self.pending = None;
                return Ok(());
            }
            if self.is_over() {
                return Err(Lost);
            }
            tokio::time::sleep(Writer::<Port>::pause()).await;
            self.rejoin_all().await;
        }
    }

    /// The place, link and volume name of each copy out of step.
    fn out_of_step(&self) -> Vec<(usize, Arc<Port>, String)> {
        let slots = self.slots.iter().enumerate();
        slots
            .filter(|(_, slot)| !slot.in_step.get())
            .map(|(place, slot)| (place, slot.port.clone(), self.record.name.clone()))
            .collect()
    }

    /// Mark the volume lost: a majority promised itself to another box.
    pub(crate) fn lose(&self) {
        if !self.over.swap(true, Ordering::AcqRel) {
            tracing::error!("{}: another box writes it now", self.record.name);
        }
    }
}

impl<Port: Link> Writer<Port> {
    /// Return once no majority has been in step for half a minute.
    pub async fn stalled(&self) {
        let mut waited = 0;
        while waited < 30 {
            tokio::time::sleep(Duration::from_secs(1)).await;
            let enough = self.in_step().len() * 2 > self.steps.len();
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
            let inner = self.inner.read().await;
            let volume = inner.claim.get();
            let kept = inner.tell(&Request::Renew { volume }).await;
            (kept, inner.out_of_step())
        };
        let find = |name: String| Request::Find { name };
        let looks = out.into_iter().map(|(place, port, name)| async move {
            port.ask_soon(find(name)).await.ok().map(|_| place)
        });
        let back: Vec<usize> = join_all(looks).await.into_iter().flatten().collect();
        let behind = {
            let mut inner = self.inner.write().await;
            for (slot, kept) in inner.slots.iter().zip(kept) {
                if !kept {
                    slot.in_step.set(false);
                }
            }
            inner.rejoin(&back).await
        };
        for place in behind {
            self.catch_up_beside(place).await;
        }
    }
}
