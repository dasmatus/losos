//! Sending a commit to every copy in step, and telling them things.

use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::Ordering;

use futures_util::future::join_all;

use crate::block::Block;
use crate::clock::Clock as _;
use crate::link::Link;
use crate::message::{Message, Reply, Request};
use crate::quorum::{Lost, Quorum};

impl<Port: Link> Quorum<Port> {
    /// Ask every copy in step the same thing; one that does not answer
    /// `Done` is out of step. How many did.
    pub async fn tell(&self, asked: &Request) -> Vec<bool> {
        self.send(&asked.clone().into()).await
    }

    async fn send(&self, asked: &Message<Request>) -> Vec<bool> {
        let asks = self.slots().iter().map(|slot| async {
            if !slot.in_step().get() {
                return false;
            }
            let answer = slot.port().ask_soon(asked.clone()).await;
            let done =
                matches!(&answer, Ok(answer) if matches!(*answer.head(), Reply::Done { .. }));
            if !done {
                let said = answer.map(Message::into_head);
                let name = slot.port().box_name();
                tracing::warn!(
                    "{}: the copy on {name} is out: {said:?}",
                    self.record().name()
                );
            }
            done
        });
        join_all(asks).await
    }

    fn keep(&self, done: &[bool]) {
        for (slot, done) in self.slots().iter().zip(done) {
            slot.in_step().set(*done);
        }
    }

    /// Send what has gathered as one commit, again and again until a
    /// majority has it. Every other request waits meanwhile.
    ///
    /// # Errors
    /// Another box took the volume over, so this writer is done.
    pub async fn commit(&mut self) -> Result<(), Lost> {
        let from = self.version();
        let to = from.next(self.claim().get().epoch());
        self.set_pending(Some(to));
        let blocks: Vec<Block> = core::mem::take(self.dirty_mut())
            .into_iter()
            .map(|(index, data)| Block::new(index, to, data))
            .collect();
        loop {
            let commit = Message::new(
                Request::Commit {
                    volume: self.claim().get(),
                    from,
                    to,
                },
                blocks.clone(),
            );
            let done = self.send(&commit).await;
            self.keep(&done);
            if self.in_step() >= self.record().majority() {
                self.set_version(to);
                self.set_pending(None);
                return Ok(());
            }
            if self.is_over() {
                return Err(Lost);
            }
            Port::Clock::rest(Self::pause()).await;
            self.rejoin_all().await;
        }
    }

    /// The place, link and volume name of each copy out of step.
    #[must_use]
    pub fn out_of_step(&self) -> Vec<(usize, Arc<Port>, String)> {
        let slots = self.slots().iter().enumerate();
        slots
            .filter(|(_, slot)| !slot.in_step().get())
            .map(|(place, slot)| (place, slot.port().clone(), self.record().name().clone()))
            .collect()
    }

    /// Mark the volume lost: a majority promised itself to another box.
    pub fn lose(&self) {
        if !self.over().swap(true, Ordering::AcqRel) {
            tracing::error!("{}: another box writes it now", self.record().name());
        }
    }
}
