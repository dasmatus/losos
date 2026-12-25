//! What changed between two trees, path by path.

use super::{DiffTrees, FileMap, FlattenTree};
use crate::error::{Error, Result};
use crate::object::{Mode, Object};
use crate::store::Store;
use crate::ObjectId;
use alloc::{
    string::{String, ToString},
    vec::Vec,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangeKind {
    Added,
    Deleted,
    Modified,
}

#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(path, kind), copy(old, new, new_mode), build)]
pub struct PathChange {
    path: String,
    kind: ChangeKind,
    old: Option<ObjectId>,
    new: Option<ObjectId>,
    /// Mode of the new entry, when there is one. `export-git` needs
    /// it for every changed path; carrying it here saves re-reading
    /// the whole new tree just for modes (the diff already read the
    /// entries that name them).
    new_mode: Option<Mode>,
}

pub trait ChangedPaths: Store + Sized {
    /// Paths that differ between two snapshots; equal subtrees prune at their
    /// root id, so a one-file edit reads only the folders on its path.
    /// # Errors
    /// Fails when the store cannot read an object.
    fn changed_paths(
        &mut self,
        old: Option<ObjectId>,
        new: Option<ObjectId>,
    ) -> Result<Vec<PathChange>> {
        let mut out = Vec::new();
        self.diff_rec(
            old.map(|id| (Mode::Dir, id)),
            new.map(|id| (Mode::Dir, id)),
            "",
            &mut out,
        )?;
        out.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(out)
    }

    /// One side of a change as a flat map under `prefix`.
    /// # Errors
    /// Fails when the store cannot read an object.
    fn side_map(&mut self, entry: Entry, prefix: &str) -> Result<FileMap> {
        let (mode, id) = entry;
        let mut out = FileMap::new();
        if mode == Mode::Gitlink {
            // A gitlink's id names a foreign commit, not a local
            // object: there is nothing to fetch, it is a leaf by fiat.
            out.insert(prefix.to_string(), entry);
            return Ok(out);
        }
        match self.get(&id)? {
            Some(Object::Tree(_)) => self.flatten_tree(&id, prefix, &mut out)?,
            Some(_) => {
                out.insert(prefix.to_string(), (mode, id));
            }
            None => return Err(Error::Missing(id)),
        }
        Ok(out)
    }
}

impl<S: Store> ChangedPaths for S {}

pub(crate) type Entry = (Mode, ObjectId);

pub(crate) trait JoinPath {
    fn join_path(&self, name: &str) -> String;
}

impl JoinPath for str {
    fn join_path(&self, name: &str) -> String {
        if self.is_empty() {
            name.to_string()
        } else {
            alloc::format!("{self}/{name}")
        }
    }
}
