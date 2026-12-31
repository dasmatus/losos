//! The copy on the writer's own box. No other box can read a sealed volume,
//! so none can write it either, and once this copy is whole it decides: what
//! the others say of versions and epochs then changes nothing. They count
//! again when this box lost its copy.

use alloc::vec;
use alloc::vec::Vec;

use crate::block::Version;
use crate::link::Link;
use crate::quorum::{Quorum, Slot};
use crate::state::State;

/// How far ahead another box's epoch may be and still be believed.
#[derive(Debug, Clone, Copy)]
#[repr(u32)]
enum Ahead {
    Most = 1024,
}

impl<Port: Link> Quorum<Port> {
    /// Whether this is the writer's own copy of a sealed volume.
    pub(crate) fn is_home(&self, slot: &Slot<Port>) -> bool {
        self.record().sealed() && slot.port().box_name() == self.claim().get().writer()
    }

    /// Whether the writer's own copy decides.
    pub(crate) fn is_rooted(&self) -> bool {
        self.rooted().get()
    }

    /// From the moment the writer's own copy is in step, it decides.
    pub(crate) fn root(&self) {
        let home = |slot: &&Slot<Port>| self.is_home(slot) && slot.in_step().get();
        if self.slots().iter().any(|slot| home(&slot)) {
            self.rooted().set(true);
        }
    }

    /// Whether enough copies are in step for a write to be safe: a majority,
    /// and the writer's own among them where that one decides.
    #[must_use]
    pub fn is_enough(&self) -> bool {
        let mut slots = self.slots().iter();
        let home_missing = slots.any(|slot| self.is_home(slot) && !slot.in_step().get());
        self.in_step() >= self.record().majority() && !(self.is_rooted() && home_missing)
    }

    /// Leave only the writer's own copy to say where the volume stands, if
    /// that copy ever took a commit. An empty one may stand for a lost one.
    pub(crate) fn trust(&self, states: &[Option<State>]) -> Vec<State> {
        let slots = self.slots().iter().zip(states);
        let mut own = slots.filter(|(slot, _)| self.is_home(slot));
        let own = own.find_map(|(_, state)| state.clone());
        if let Some(own) = own.filter(|own| own.version() != Version::default()) {
            self.rooted().set(true);
            return vec![own];
        }
        states.iter().flatten().cloned().collect()
    }

    /// The newest epoch to go beyond: any copy's, or one near this box's own
    /// where that copy decides.
    pub(crate) fn newest_epoch(&self, states: &[Option<State>], trusted: &[State]) -> u32 {
        let epochs = |state: &State| state.epoch();
        let own = trusted.iter().map(epochs).max().unwrap_or_default();
        let near = |epoch: &u32| *epoch <= own.saturating_add(Ahead::Most as u32);
        let all = states.iter().flatten().map(epochs);
        all.filter(|epoch| !self.is_rooted() || near(epoch))
            .max()
            .unwrap_or_default()
    }

    /// Whether another box's epoch is too far off to follow.
    pub(crate) fn is_far(&self, state: &State) -> bool {
        let most = self
            .claim()
            .get()
            .epoch()
            .saturating_add(Ahead::Most as u32);
        self.is_rooted() && state.epoch() > most
    }
}
