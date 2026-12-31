//! Looking after copies that are out of step: getting back a promise from
//! one that was out of reach, and noticing when the volume is lost.

use alloc::vec::Vec;

use futures_util::future::join_all;

use crate::link::Link;
use crate::message::{Reply, Request};
use crate::quorum::Quorum;
use crate::state::State;

impl<Port: Link> Quorum<Port> {
    /// Look at the copies at `places` that are out of step. One at the
    /// writer's version is back at once; the places of those that need
    /// copying are returned.
    pub async fn rejoin(&mut self, places: &[usize]) -> Vec<usize> {
        let mut behind = Vec::new();
        let mut taken = 0;
        for place in places.iter().copied() {
            if self.slots()[place].in_step().get() {
                continue;
            }
            let port = self.slots()[place].port().clone();
            let Some(state) = self.look_or_renew(&port).await else {
                continue;
            };
            if self.is_far(&state) {
                continue;
            }
            let mine = self.claim().get();
            let other = state.epoch() >= mine.epoch()
                && (state.epoch(), state.promised()) != (mine.epoch(), mine.writer());
            if other {
                taken += 1;
            }
            if !self.regain(&port, &state, other).await {
                continue;
            }
            if state.version() == self.version() || Some(state.version()) == *self.pending() {
                self.slots()[place].in_step().set(true);
                tracing::info!("{}: {} is back", self.record().name(), port.box_name());
            } else if !(self.is_rooted() && self.is_home(&self.slots()[place])) {
                // Where the writer's own copy decides it is never behind.
                behind.push(place);
            }
        }
        if taken >= self.record().majority() && !self.is_rooted() {
            self.lose();
        }
        behind
    }

    /// The copy at `port`, if it is one of this volume.
    pub async fn look(&self, port: &Port) -> Option<State> {
        self.found(port)
            .await?
            .filter(|state| *state.record().id() == *self.record().id())
    }

    async fn found(&self, port: &Port) -> Option<Option<State>> {
        let name = self.record().name().clone();
        match port
            .ask_soon(Request::Find { name })
            .await
            .ok()?
            .into_head()
        {
            Reply::Found { state } => Some(state),
            _ => None,
        }
    }

    /// [`Quorum::look`], and where the box has lost its copy, as one that
    /// was erased has, give it an empty one to fill. Only a writer with a
    /// majority does this, so the empty copy never counts for a lost one.
    async fn look_or_renew(&self, port: &Port) -> Option<State> {
        if let Some(there) = self.found(port).await? {
            return (*there.record().id() == *self.record().id()).then_some(there);
        }
        let record = self.record().clone();
        let made = port.ask_soon(Request::Create { record }).await.ok()?;
        if !matches!(*made.head(), Reply::Done { .. }) {
            return None;
        }
        self.look(port).await
    }

    /// Have the copy at `port` promised to this writer again. When another
    /// box got as far as its promise, this writer moves to a newer epoch,
    /// but only while a majority shows it never lost its place.
    pub async fn regain(&mut self, port: &Port, state: &State, other: bool) -> bool {
        let mine = self.claim().get();
        if state.epoch() == mine.epoch() && !other {
            return true;
        }
        if !other {
            return Self::promise(port, &mine, state.epoch()).await.is_some();
        }
        if state.writer().is_some() || self.in_step() < self.record().majority() {
            return false;
        }
        let over = mine.epoch();
        let Some(next) = state.epoch().checked_add(1) else {
            return false;
        };
        self.claim().raise(next);
        let volume = &self.claim().get();
        let asks = self.slots().iter().map(|slot| async {
            slot.in_step().get() && Self::promise(slot.port(), volume, over).await.is_some()
        });
        let kept = join_all(asks).await;
        for (slot, kept) in self.slots().iter().zip(kept) {
            slot.in_step().set(kept);
        }
        self.in_step() >= self.record().majority()
            && Self::promise(port, volume, state.epoch()).await.is_some()
    }
}
