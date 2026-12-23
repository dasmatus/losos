//! Looking after copies that are out of step: getting back a promise from
//! one that was out of reach, and noticing when the volume is lost.

use futures_util::future::join_all;

use crate::link::Link;
use crate::message::{Reply, Request};
use crate::state::State;
use crate::writer::Inner;

impl<Port: Link> Inner<Port> {
    /// Look at the copies at `places` that are out of step. One at the
    /// writer's version is back at once; the places of those that need
    /// copying are returned.
    pub(crate) async fn rejoin(&mut self, places: &[usize]) -> Vec<usize> {
        let mut behind = Vec::new();
        let mut taken = 0;
        for place in places.iter().copied() {
            if self.slots[place].in_step.get() {
                continue;
            }
            let port = self.slots[place].port.clone();
            let Some(state) = self.look_or_renew(&port).await else {
                continue;
            };
            let other = state.epoch >= self.holder.epoch
                && (state.epoch, state.promised.as_str())
                    != (self.holder.epoch, self.holder.writer.as_str());
            if other {
                taken += 1;
            }
            if !self.regain(&port, &state, other).await {
                continue;
            }
            if state.version == self.version || Some(state.version) == self.pending {
                self.slots[place].in_step.set(true);
                tracing::info!("{}: {} is back", self.record.name, port.box_name());
            } else {
                behind.push(place);
            }
        }
        if taken >= self.record.majority() {
            self.lose();
        }
        behind
    }

    /// The copy at `port`, if it is one of this volume.
    pub(crate) async fn look(&self, port: &Port) -> Option<State> {
        self.found(port)
            .await?
            .filter(|state| state.record.id == self.record.id)
    }

    async fn found(&self, port: &Port) -> Option<Option<State>> {
        let name = self.record.name.clone();
        match port.ask_soon(Request::Find { name }).await.ok()?.head {
            Reply::Found { state } => Some(state),
            _ => None,
        }
    }

    /// [`Inner::look`], and where the box has lost its copy, as one that
    /// was erased has, give it an empty one to fill. Only a writer with a
    /// majority does this, so the empty copy never counts for a lost one.
    async fn look_or_renew(&self, port: &Port) -> Option<State> {
        if let Some(there) = self.found(port).await? {
            return (there.record.id == self.record.id).then_some(there);
        }
        let record = self.record.clone();
        let made = port.ask_soon(Request::Create { record }).await.ok()?;
        if !matches!(made.head, Reply::Done { .. }) {
            return None;
        }
        self.look(port).await
    }

    /// Have the copy at `port` promised to this writer again. When another
    /// box got as far as its promise, this writer moves to a newer epoch,
    /// but only while a majority shows it never lost its place.
    pub(crate) async fn regain(&mut self, port: &Port, state: &State, other: bool) -> bool {
        if state.epoch == self.holder.epoch && !other {
            return true;
        }
        if !other {
            return Self::promise(port, &self.holder, state.epoch)
                .await
                .is_some();
        }
        if state.writer.is_some() || self.in_step() < self.record.majority() {
            return false;
        }
        let over = self.holder.epoch;
        self.holder.epoch = state.epoch + 1;
        let volume = &self.holder;
        let asks = self.slots.iter().map(|slot| async {
            slot.in_step.get() && Self::promise(&slot.port, volume, over).await.is_some()
        });
        let kept = join_all(asks).await;
        for (slot, kept) in self.slots.iter().zip(kept) {
            slot.in_step.set(kept);
        }
        self.in_step() >= self.record.majority()
            && Self::promise(port, &self.holder, state.epoch)
                .await
                .is_some()
    }
}
