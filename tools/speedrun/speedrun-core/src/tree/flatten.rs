//! A stored tree back to a flat file map.

use super::*;
use crate::error::Result;
use crate::object::MODE_DIR;
use crate::store::{tree_entries, Store};
use crate::ObjectId;

/// Flatten a tree back into a snapshot map.
pub fn flatten<S: Store>(
    store: &mut S,
    tree: &ObjectId,
    prefix: &str,
    out: &mut FileMap,
) -> Result<()> {
    for e in tree_entries(store, tree)? {
        let path = if prefix.is_empty() {
            e.name.clone()
        } else {
            alloc::format!("{prefix}/{}", e.name)
        };
        if e.mode == MODE_DIR {
            flatten(store, &e.id, &path, out)?;
        } else {
            out.insert(path, (e.mode, e.id));
        }
    }
    Ok(())
}

pub fn flatten_root<S: Store>(store: &mut S, tree: &ObjectId) -> Result<FileMap> {
    let mut out = FileMap::new();
    flatten(store, tree, "", &mut out)?;
    Ok(out)
}
