//! What changed between two trees, path by path.

use super::*;
use crate::error::{Error, Result};
use crate::object::{Object, MODE_DIR};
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathChange {
    pub path: String,
    pub kind: ChangeKind,
    pub old: Option<ObjectId>,
    pub new: Option<ObjectId>,
    /// Mode of the new entry, when there is one. `export-git` needs
    /// it for every changed path; carrying it here saves re-reading
    /// the whole new tree just for modes (the diff already read the
    /// entries that name them).
    pub new_mode: Option<u32>,
}

/// Paths that differ between two snapshots. Equal subtrees prune at
/// their root id — their entries are never read — so diffing a large
/// tree after a one-file edit touches only the directories on that
/// file's path. "No conflicts" starts here: nothing outside the
/// changed set is ever rewritten.
pub fn changed_paths<S: Store>(
    store: &mut S,
    old: Option<ObjectId>,
    new: Option<ObjectId>,
) -> Result<Vec<PathChange>> {
    let mut out = Vec::new();
    diff_rec(
        store,
        old.map(|id| (MODE_DIR, id)),
        new.map(|id| (MODE_DIR, id)),
        "",
        &mut out,
    )?;
    out.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(out)
}

pub(crate) type Entry = (u32, ObjectId);

pub(crate) fn join_path(prefix: &str, name: &str) -> String {
    if prefix.is_empty() {
        name.to_string()
    } else {
        alloc::format!("{prefix}/{name}")
    }
}

pub(crate) fn side_map<S: Store>(store: &mut S, entry: Entry, prefix: &str) -> Result<FileMap> {
    let (mode, id) = entry;
    let mut out = FileMap::new();
    if mode == crate::object::MODE_GITLINK {
        // A gitlink's id names a foreign commit, not a local
        // object: there is nothing to fetch, it is a leaf by fiat.
        out.insert(prefix.to_string(), entry);
        return Ok(out);
    }
    match store.get(&id)? {
        Some(Object::Tree(_)) => flatten(store, &id, prefix, &mut out)?,
        Some(_) => {
            out.insert(prefix.to_string(), (mode, id));
        }
        None => return Err(Error::Missing(id)),
    }
    Ok(out)
}
