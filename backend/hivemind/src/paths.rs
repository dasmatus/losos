//! Reading and changing a hive by path. Every change makes new folder
//! objects from the changed entry up to a new root; the old ones stay
//! until nothing points at them, so both versions can still be merged.

use alloc::string::ToString;
use alloc::vec::Vec;

use crate::clock::VersionVector;
use crate::error::Error;
use crate::hive::Hive;
use crate::id::ObjectId;
use crate::object::{Entry, Kind, Object};
use crate::seal::Seal;
use crate::store::Store;

/// What a change puts at the end of its path.
#[derive(Debug, Clone, Copy)]
pub enum Leaf {
    Put { kind: Kind, id: ObjectId, size: u64 },
    Delete,
}

impl<S: Store, C: Seal> Hive<S, C> {
    /// The entries of the folder `id`, tombstones included.
    ///
    /// # Errors
    /// As [`Hive::get`], and [`Error::Malformed`] when `id` is no folder.
    pub fn entries(&self, id: &ObjectId) -> Result<Vec<Entry>, Error> {
        match self.get(id)? {
            Object::Tree(entries) => Ok(entries),
            _ => Err(Error::Malformed),
        }
    }

    /// The live entry at `path` under `root`, if any.
    ///
    /// # Errors
    /// As [`Hive::entries`].
    pub fn lookup(&self, root: &ObjectId, path: &[&str]) -> Result<Option<Entry>, Error> {
        let Some((last, dirs)) = path.split_last() else {
            return Ok(None);
        };
        let mut folder = *root;
        for dir in dirs {
            match self.live(&folder, dir)? {
                Some(e) if e.kind() == Kind::Dir => folder = e.id(),
                _ => return Ok(None),
            }
        }
        self.live(&folder, last)
    }

    fn live(&self, folder: &ObjectId, name: &str) -> Result<Option<Entry>, Error> {
        Ok(self
            .entries(folder)?
            .into_iter()
            .find(|e| *e.name() == name && !e.deleted()))
    }

    /// A new root with `leaf` at `path`, folders made on the way.
    ///
    /// # Errors
    /// As [`Hive::put`] and [`Hive::entries`]; [`Error::Missing`] for an
    /// empty path.
    pub fn change(
        &mut self,
        root: &ObjectId,
        path: &[&str],
        leaf: Leaf,
    ) -> Result<ObjectId, Error> {
        let Some((name, rest)) = path.split_first() else {
            return Err(Error::Missing);
        };
        let mut entries = self.entries(root)?;
        let at = entries.iter().position(|e| *e.name() == *name);
        let old = at.map(|i| entries[i].clone());
        let clock = old
            .as_ref()
            .map_or_else(VersionVector::default, |e| e.clock().clone());
        let mut next = Entry::build()
            .name((*name).to_string())
            .kind(Kind::Dir)
            .id(*root)
            .size(0)
            .clock(clock)
            .writer(self.me())
            .deleted(false)
            .done();
        next.clock_mut().bump(self.me());
        if rest.is_empty() {
            match leaf {
                Leaf::Put { kind, id, size } => {
                    next.set_kind(kind);
                    next.set_id(id);
                    next.set_size(size);
                }
                Leaf::Delete => {
                    let gone = old.ok_or(Error::Missing)?;
                    next.set_kind(gone.kind());
                    next.set_id(gone.id());
                    next.set_deleted(true);
                }
            }
        } else {
            let below = match old {
                Some(e) if e.kind() == Kind::Dir && !e.deleted() => e.id(),
                _ => self.empty_tree()?,
            };
            next.set_id(self.change(&below, rest, leaf)?);
        }
        match at {
            Some(i) => entries[i] = next,
            None => entries.push(next),
        }
        entries.sort_by(|a, b| a.name().cmp(b.name()));
        self.put(&Object::Tree(entries))
    }
}
