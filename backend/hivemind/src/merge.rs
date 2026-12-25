//! Merging two versions of a person's folders, written apart on two
//! boxes. Nothing is lost: a later write wins, an edit wins over a
//! concurrent delete, and two concurrent edits of one file keep both,
//! the other as "name (from box)". Both roots must be held here.
//! The result is the same on every box and in any order of merging:
//! among concurrent versions the higher writer id wins, and nothing in
//! a merged entry depends on which box merged it.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::clock::Order;
use crate::error::Error;
use crate::hive::Hive;
use crate::id::ObjectId;
use crate::object::{Entry, Kind, Object};
use crate::seal::Seal;
use crate::store::Store;

/// Names a box in a conflict copy's name.
pub trait BoxNames {
    fn name_of(&self, box_id: u64) -> String;
}

impl<S: Store, C: Seal> Hive<S, C> {
    /// One folder holding everything of `ours` and `theirs`.
    ///
    /// # Errors
    /// As [`Hive::entries`] and [`Hive::put`].
    pub fn merge_trees(
        &mut self,
        ours: &ObjectId,
        theirs: &ObjectId,
        names: &dyn BoxNames,
    ) -> Result<ObjectId, Error> {
        if ours == theirs {
            return Ok(*ours);
        }
        let mut both: BTreeMap<String, (Option<Entry>, Option<Entry>)> = BTreeMap::new();
        for e in self.entries(ours)? {
            let name = e.name().clone();
            both.entry(name).or_default().0 = Some(e);
        }
        for e in self.entries(theirs)? {
            let name = e.name().clone();
            both.entry(name).or_default().1 = Some(e);
        }
        let mut taken: BTreeSet<String> = both.keys().cloned().collect();
        let mut out = Vec::new();
        for pair in both.into_values() {
            match pair {
                (Some(a), Some(b)) => {
                    let (kept, copy) = self.merge_entries(a, b, names)?;
                    out.push(kept);
                    if let Some(mut copy) = copy {
                        copy.set_name(Self::free_name(copy.name(), &mut taken));
                        out.push(copy);
                    }
                }
                (Some(one), None) | (None, Some(one)) => out.push(one),
                (None, None) => {}
            }
        }
        out.sort_by(|a, b| a.name().cmp(b.name()));
        self.put(&Object::Tree(out))
    }

    /// The entry that keeps the name, and a conflict copy when two
    /// concurrent edits of one file both stay.
    fn merge_entries(
        &mut self,
        a: Entry,
        b: Entry,
        names: &dyn BoxNames,
    ) -> Result<(Entry, Option<Entry>), Error> {
        match a.clock().compare(b.clock()) {
            Order::After => return Ok((a, None)),
            Order::Before => return Ok((b, None)),
            Order::Equal | Order::Concurrent => {}
        }
        let clock = a.clock().joined(b.clock());
        let (win, lose) = if (a.writer(), a.id()) >= (b.writer(), b.id()) {
            (a, b)
        } else {
            (b, a)
        };
        if win.id() == lose.id() && win.deleted() == lose.deleted() && win.kind() == lose.kind() {
            return Ok((win.with_clock(clock), None));
        }
        Ok(match (win.deleted(), lose.deleted()) {
            (true, false) => (lose.with_clock(clock), None),
            (_, true) => (win.with_clock(clock), None),
            (false, false) if win.kind() == Kind::Dir && lose.kind() == Kind::Dir => {
                let id = self.merge_trees(&win.id(), &lose.id(), names)?;
                (win.with_id(id).with_clock(clock), None)
            }
            (false, false) => {
                let name = Self::conflict_name(lose.name(), &names.name_of(lose.writer()));
                let theirs = lose.clock().only(lose.writer());
                let copy = lose.with_name(name).with_clock(theirs);
                (win.with_clock(clock), Some(copy))
            }
        })
    }

    /// `name`, or `name 2`, `name 3`, … when a file already has it.
    fn free_name(name: &str, taken: &mut BTreeSet<String>) -> String {
        let mut candidate = String::from(name);
        let mut n = 2_u32;
        while taken.contains(&candidate) {
            candidate = Self::conflict_suffix(name, &format!(" {n}"));
            n = n.saturating_add(1);
        }
        taken.insert(candidate.clone());
        candidate
    }

    fn conflict_name(name: &str, from: &str) -> String {
        Self::conflict_suffix(name, &format!(" (from {from})"))
    }

    /// `suffix` put before the extension of `name`.
    fn conflict_suffix(name: &str, suffix: &str) -> String {
        match name.rfind('.').filter(|i| *i > 0) {
            Some(dot) => format!("{}{suffix}{}", &name[..dot], &name[dot..]),
            None => format!("{name}{suffix}"),
        }
    }
}
