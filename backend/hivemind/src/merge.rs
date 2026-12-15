//! Merging two versions of a person's folders, written apart on two
//! boxes. Nothing is lost: a later write wins, an edit wins over a
//! concurrent delete, and two concurrent edits of one file keep both,
//! the other as "name (from box)". Both roots must be held here.

use alloc::collections::BTreeMap;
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
            let name = e.name.clone();
            both.entry(name).or_default().0 = Some(e);
        }
        for e in self.entries(theirs)? {
            let name = e.name.clone();
            both.entry(name).or_default().1 = Some(e);
        }
        let mut out = Vec::new();
        for pair in both.into_values() {
            match pair {
                (Some(a), Some(b)) => out.extend(self.merge_entries(a, b, names)?),
                (Some(one), None) | (None, Some(one)) => out.push(one),
                (None, None) => {}
            }
        }
        out.sort_by(|a, b| a.name.cmp(&b.name));
        self.put(&Object::Tree(out))
    }

    fn merge_entries(
        &mut self,
        a: Entry,
        b: Entry,
        names: &dyn BoxNames,
    ) -> Result<Vec<Entry>, Error> {
        if a.id == b.id && a.deleted == b.deleted && a.kind == b.kind {
            let clock = a.clock.joined(&b.clock);
            return Ok(alloc::vec![Entry { clock, ..a }]);
        }
        match a.clock.compare(&b.clock) {
            Order::Equal | Order::After => return Ok(alloc::vec![a]),
            Order::Before => return Ok(alloc::vec![b]),
            Order::Concurrent => {}
        }
        let clock = a.clock.joined(&b.clock);
        Ok(match (a.deleted, b.deleted) {
            (true, false) => alloc::vec![Entry { clock, ..b }],
            (_, true) => alloc::vec![Entry { clock, ..a }],
            (false, false) if a.kind == Kind::Dir && b.kind == Kind::Dir => {
                let id = self.merge_trees(&a.id, &b.id, names)?;
                alloc::vec![Entry {
                    id,
                    clock,
                    writer: self.me,
                    ..a
                }]
            }
            (false, false) => {
                let a_wins = (a.clock.total(), a.writer) >= (b.clock.total(), b.writer);
                let (win, lose) = if a_wins { (a, b) } else { (b, a) };
                let copy = Self::conflict_name(&lose.name, &names.name_of(lose.writer));
                alloc::vec![Entry { clock, ..win }, Entry { name: copy, ..lose }]
            }
        })
    }

    fn conflict_name(name: &str, from: &str) -> String {
        match name.rfind('.').filter(|i| *i > 0) {
            Some(dot) => format!("{} (from {from}){}", &name[..dot], &name[dot..]),
            None => format!("{name} (from {from})"),
        }
    }
}
