//! Pull requests stacked on each other: one whose base is the head branch
//! of another open one goes on top of it.

use crate::records::Issue;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec;
use alloc::vec::Vec;
use serde::Serialize;

/// Where one is in its stack: `place` of `size`, the lowest being 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get, new)]
pub struct StackPlace {
    place: usize,
    size: usize,
}

/// The stacks of one repository's open pull requests, by their numbers.
#[derive(Debug, Clone, Default)]
pub struct Stacks {
    /// The one each is stacked on.
    below: BTreeMap<i64, i64>,
    places: BTreeMap<i64, StackPlace>,
}

impl Stacks {
    /// Out of a repository's pull requests; closed ones hold no stack. Of
    /// two with the same head branch, the older one carries the stack.
    #[must_use]
    pub fn of<'a>(pulls: impl IntoIterator<Item = &'a Issue>) -> Stacks {
        let open: BTreeMap<i64, (&str, &str)> = pulls
            .into_iter()
            .filter(|pull| pull.is_pull() && !pull.closed())
            .filter_map(|pull| {
                let head = pull.head_branch().as_deref()?;
                Some((pull.number(), (head, pull.base_branch().as_deref()?)))
            })
            .collect();
        let mut heads = BTreeMap::new();
        for (number, (head, _)) in &open {
            heads.entry(*head).or_insert(*number);
        }
        let below = open
            .iter()
            .filter_map(|(number, (_, base))| Some((*number, *heads.get(base)?)))
            .collect();
        let mut stacks = Stacks {
            below,
            places: BTreeMap::new(),
        };
        stacks.places = stacks.placed(open.keys().copied());
        stacks
    }

    /// The size counts from the lowest one, through this one, to the end of
    /// the longest way up from it: where two are stacked on the same one,
    /// each counts its own way.
    fn placed(&self, numbers: impl Iterator<Item = i64>) -> BTreeMap<i64, StackPlace> {
        let mut depths = BTreeMap::new();
        let mut above: BTreeMap<i64, usize> = BTreeMap::new();
        for number in numbers {
            let Some(down) = self.down(number) else {
                continue;
            };
            depths.insert(number, down.len());
            for (steps, lower) in down.iter().enumerate() {
                let most = above.entry(*lower).or_default();
                *most = steps.max(*most);
            }
        }
        depths
            .into_iter()
            .map(|(number, place)| (number, StackPlace::new(place, place + above[&number])))
            .filter(|(_, place)| place.size > 1)
            .collect()
    }

    /// `number` and those under it, down to the lowest. `None` when they go
    /// in a circle, which has no lowest one.
    fn down(&self, number: i64) -> Option<Vec<i64>> {
        let mut seen = BTreeSet::from([number]);
        let mut down = vec![number];
        let mut at = number;
        while let Some(lower) = self.below.get(&at) {
            if !seen.insert(*lower) {
                return None;
            }
            down.push(*lower);
            at = *lower;
        }
        Some(down)
    }

    /// Its place, `None` for one that is not stacked.
    #[must_use]
    pub fn place(&self, number: i64) -> Option<StackPlace> {
        self.places.get(&number).copied()
    }

    /// The stack as `number` sees it: those under it from the lowest up,
    /// itself, then all that is stacked on it, each before what is on it.
    #[must_use]
    pub fn line(&self, number: i64) -> Vec<i64> {
        if self.place(number).is_none() {
            return Vec::new();
        }
        let mut line = self.down(number).unwrap_or_default();
        line.reverse();
        let mut next = self.on(number);
        while let Some(upper) = next.pop() {
            line.push(upper);
            next.extend(self.on(upper));
        }
        line
    }

    /// Those stacked right on `number`, the newest first.
    fn on(&self, number: i64) -> Vec<i64> {
        self.below
            .iter()
            .rev()
            .filter(|(_, lower)| **lower == number)
            .map(|(upper, _)| *upper)
            .collect()
    }
}
