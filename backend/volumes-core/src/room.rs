//! How much new data the boxes have room for once every piece is kept in
//! several copies, each on a box of its own.

use alloc::vec;
use alloc::vec::Vec;

use crate::state::About;

/// The free bytes of the boxes that take copies.
#[derive(losos_fields::Fields)]
#[fields(names(words), get)]
pub struct Room(Vec<u64>);

impl Room {
    /// The boxes that can hold copies of one volume, picked as a new one
    /// picks them: `me` first, sharing or not, then the roomiest that share
    /// their storage and are in reach of every box before them.
    pub fn together<'a>(me: &'a About, others: impl Iterator<Item = &'a About>) -> Self {
        let mut others: Vec<&About> = others.collect();
        others.sort_by_key(|about| (core::cmp::Reverse(about.free()), about.name()));
        let mut group = vec![me];
        for about in others {
            if about.shares()
                && group
                    .iter()
                    .all(|one| one.paired_with(about) || one.knows(about))
            {
                group.push(about);
            }
        }
        Self(group.into_iter().map(About::free).collect())
    }

    /// The most new data that fits in `copies` copies. One roomy box cannot
    /// make up for the others, since it never holds two copies of a piece:
    /// so the largest boxes are left out in turn, and the tightest counts.
    #[must_use]
    pub fn for_copies(&self, copies: usize) -> u64 {
        if copies == 0 || self.0.len() < copies {
            return 0;
        }
        let mut free = self.0.clone();
        free.sort_unstable_by(|one, two| two.cmp(one));
        let fits = (0..copies).map(|full| {
            let rest: u128 = free[full..].iter().copied().map(u128::from).sum();
            rest / (copies - full) as u128
        });
        let least = fits.min().unwrap_or(0);
        u64::try_from(least).unwrap_or(u64::MAX)
    }
}

#[cfg(test)]
mod tests;
