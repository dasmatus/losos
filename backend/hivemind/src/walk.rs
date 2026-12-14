//! The lazy fetch: what a standby must ask the home box for so a person
//! can list one folder or open one file, and nothing else. It runs on
//! the box that wants the objects, so that box must hold the person's
//! key (a live session); everything it receives is checked by id.

use alloc::string::String;
use alloc::vec::Vec;

use crate::error::Error;
use crate::hive::Hive;
use crate::id::ObjectId;
use crate::object::Object;
use crate::seal::Seal;
use crate::store::Store;

/// How far a walk reaches.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Scope {
    /// The folders down to `path` and, if it is a file, its chunks.
    Path(Vec<String>),
    /// Everything under the root: the home box taking a standby's writes.
    Everything,
}

/// A walk in progress: ids still to look at, each with its depth.
#[derive(Debug)]
pub struct Walk {
    scope: Scope,
    pending: Vec<(ObjectId, usize)>,
}

impl Walk {
    #[must_use]
    pub fn new(root: ObjectId, scope: Scope) -> Self {
        Self {
            scope,
            pending: alloc::vec![(root, 0)],
        }
    }

    /// Expand every pending object this box already holds, and return
    /// the ids to ask for next; empty when the walk is done.
    ///
    /// # Errors
    /// As [`Hive::get`].
    pub fn wants<S: Store, C: Seal>(&mut self, hive: &Hive<S, C>) -> Result<Vec<ObjectId>, Error> {
        let mut missing = Vec::new();
        while let Some((id, depth)) = self.pending.pop() {
            if hive.store.has(&id) {
                let object = hive.get(&id)?;
                self.expand(&object, depth);
            } else {
                missing.push((id, depth));
            }
        }
        let ids = missing.iter().map(|(id, _)| *id).collect();
        self.pending = missing;
        Ok(ids)
    }

    /// Keep sealed bytes the other box sent for `id`, after checking
    /// they open to the object the id names.
    ///
    /// # Errors
    /// [`Error::Unsealed`], [`Error::WrongId`] or [`Error::Malformed`].
    pub fn receive<S: Store, C: Seal>(
        &self,
        hive: &mut Hive<S, C>,
        id: ObjectId,
        sealed: Vec<u8>,
    ) -> Result<(), Error> {
        hive.open(&id, &sealed)?;
        hive.store.put(id, sealed);
        Ok(())
    }

    fn expand(&mut self, object: &Object, depth: usize) {
        match (object, &self.scope) {
            (Object::Chunk(_), _) => {}
            (Object::File { chunks, .. }, _) => {
                self.pending.extend(chunks.iter().map(|c| (*c, depth + 1)));
            }
            (Object::Tree(entries), Scope::Everything) => {
                let live = entries.iter().filter(|e| !e.deleted);
                self.pending.extend(live.map(|e| (e.id, depth + 1)));
            }
            (Object::Tree(entries), Scope::Path(path)) => {
                let next = path
                    .get(depth)
                    .and_then(|name| entries.iter().find(|e| !e.deleted && e.name == *name));
                if let Some(entry) = next {
                    self.pending.push((entry.id, depth + 1));
                }
            }
        }
    }
}
