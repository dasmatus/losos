//! Version vectors: which box wrote how many times, so two boxes can tell
//! whether one write came after another or both happened apart.

use alloc::collections::BTreeMap;

/// How two version vectors relate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    Equal,
    Before,
    After,
    Concurrent,
}

/// One counter per box id. A box bumps its own counter on each write.
#[derive(Debug, Clone, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(names(value), get, edit, new)]
pub struct VersionVector(BTreeMap<u64, u64>);

impl VersionVector {
    /// A vector with one write by `writer`.
    #[must_use]
    pub fn first(writer: u64) -> Self {
        let mut vv = Self::default();
        vv.bump(writer);
        vv
    }

    /// Count one more write by `writer`. A counter at `u64::MAX` stays
    /// there rather than wrapping back below its peers.
    pub fn bump(&mut self, writer: u64) {
        let count = self.0.entry(writer).or_insert(0);
        *count = count.saturating_add(1);
    }

    /// Only `writer`'s own counter: the clock of a conflict copy, which
    /// is then the same whichever merge made it.
    #[must_use]
    pub fn only(&self, writer: u64) -> Self {
        Self(BTreeMap::from([(writer, self.count(writer))]))
    }

    /// The counter of `writer`, zero when it never wrote.
    #[must_use]
    pub fn count(&self, writer: u64) -> u64 {
        self.0.get(&writer).copied().unwrap_or(0)
    }

    /// The total number of writes, which breaks ties between concurrent
    /// versions together with the writer's id.
    #[must_use]
    pub fn total(&self) -> u64 {
        self.0.values().fold(0, |sum, n| sum.saturating_add(*n))
    }

    /// How `self` relates to `other`.
    #[must_use]
    pub fn compare(&self, other: &Self) -> Order {
        let mut less = false;
        let mut more = false;
        for writer in self.0.keys().chain(other.0.keys()) {
            let (a, b) = (self.count(*writer), other.count(*writer));
            less |= a < b;
            more |= a > b;
        }
        match (less, more) {
            (false, false) => Order::Equal,
            (true, false) => Order::Before,
            (false, true) => Order::After,
            (true, true) => Order::Concurrent,
        }
    }

    /// The smallest vector that is at or after both.
    #[must_use]
    pub fn joined(&self, other: &Self) -> Self {
        let mut out = self.clone();
        for (writer, n) in &other.0 {
            let slot = out.0.entry(*writer).or_insert(0);
            *slot = (*slot).max(*n);
        }
        out
    }
}
