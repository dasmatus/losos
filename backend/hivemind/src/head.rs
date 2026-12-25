//! A head: the one thing a box pushes. It names a person's root and how
//! many writes each box made, and is about a hundred bytes. Nothing here
//! signs it: a caller takes heads only from a box it has authenticated,
//! and an old head heard again is never newer, so it changes nothing.

use alloc::vec::Vec;

use crate::clock::{Order, VersionVector};
use crate::codec::{Reader, Writer};
use crate::error::Error;
use crate::id::ObjectId;

/// A person's root as one box last saw it.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(clock), copy(root), new)]
pub struct Head {
    root: ObjectId,
    clock: VersionVector,
}

impl Head {
    /// The bytes a box signs and sends.
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut w = Writer::default();
        w.id(&self.root);
        w.clock(&self.clock);
        w.into_value()
    }

    /// # Errors
    /// [`Error::Malformed`] when `bytes` is not one head.
    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
        let mut r = Reader::new(bytes);
        let head = Self {
            root: r.id()?,
            clock: r.clock()?,
        };
        r.end()?;
        Ok(head)
    }

    /// What this box must do on hearing `theirs`: nothing, take it as
    /// it is, or merge the two roots.
    #[must_use]
    pub fn next_step(&self, theirs: &Self) -> Step {
        if self.root == theirs.root {
            return Step::Nothing;
        }
        match self.clock.compare(&theirs.clock) {
            Order::Before => Step::Take,
            Order::Concurrent => Step::Merge,
            Order::Equal | Order::After => Step::Nothing,
        }
    }
}

/// See [`Head::next_step`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Nothing,
    Take,
    Merge,
}

impl Head {
    /// The head after this box (`me`) wrote a new `root`.
    #[must_use]
    pub fn advanced(&self, root: ObjectId, me: u64) -> Self {
        let mut clock = self.clock.clone();
        clock.bump(me);
        Self { root, clock }
    }
}
