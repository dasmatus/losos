//! Nested tree objects from a flat file map.

use super::*;
use crate::error::{Error, Result};
use crate::object::{Object, TreeEntry, MODE_DIR};
use crate::store::Store;
use crate::ObjectId;
use alloc::{string::ToString, vec::Vec};

pub(crate) fn valid_path(path: &str) -> Result<()> {
    if path.is_empty() || path.starts_with('/') || path.ends_with('/') {
        return Err(Error::InvalidPath(path.to_string()));
    }
    for part in path.split('/') {
        if part.is_empty() || part == "." || part == ".." {
            return Err(Error::InvalidPath(path.to_string()));
        }
    }
    Ok(())
}

/// Build nested tree objects from a flat snapshot and return the root.
pub fn build_tree<S: Store>(store: &mut S, files: &FileMap) -> Result<ObjectId> {
    let (root, objects) = tree_objects(files)?;
    for (_, obj) in &objects {
        store.put(obj)?;
    }
    Ok(root)
}

/// Compute every tree object for a flat snapshot without touching a
/// store, returning the root id and the objects (post-order). The
/// CLI's fast path: hashing the trees purely and comparing the root
/// id against the current head costs no store writes at all when
/// nothing changed — the common case for `status` — and the objects
/// are inserted only when a snapshot is actually created.
///
/// No path strings are cloned and no global sort runs: FileMap
/// iterates in byte order, every directory's files form one
/// contiguous interval in that order (prefix sets are intervals),
/// so grouping by first component at a byte offset over borrowed
/// slices suffices; only the entry names of each finished tree are
/// allocated, and only once.
pub fn tree_objects(files: &FileMap) -> Result<(ObjectId, Vec<(ObjectId, Object)>)> {
    for p in files.keys() {
        valid_path(p)?;
    }
    struct Item<'a> {
        path: &'a str,
        mode: u32,
        id: ObjectId,
    }
    fn build_range(
        items: &[Item<'_>],
        offset: usize,
        objects: &mut Vec<(ObjectId, Object)>,
    ) -> ObjectId {
        let mut entries: Vec<TreeEntry> = Vec::new();
        let mut i = 0;
        while i < items.len() {
            let rest = &items[i].path[offset..];
            let head = rest.split('/').next().unwrap_or("");
            if !rest.contains('/') {
                entries.push(TreeEntry {
                    name: head.to_string(),
                    mode: items[i].mode,
                    id: items[i].id,
                });
                i += 1;
                continue;
            }
            let prefix = alloc::format!("{head}/");
            let mut j = i + 1;
            while j < items.len() && items[j].path[offset..].starts_with(&prefix) {
                j += 1;
            }
            let sub_id = build_range(&items[i..j], offset + head.len() + 1, objects);
            entries.push(TreeEntry {
                name: head.to_string(),
                mode: MODE_DIR,
                id: sub_id,
            });
            i = j;
        }
        entries.sort_by(|a, b| a.name.cmp(&b.name));
        let tree = Object::Tree(entries);
        let id = tree.id();
        objects.push((id, tree));
        id
    }
    let items: Vec<Item<'_>> = files
        .iter()
        .map(|(p, (mode, id))| Item {
            path: p.as_str(),
            mode: *mode,
            id: *id,
        })
        .collect();
    let mut objects = Vec::new();
    let root = build_range(&items, 0, &mut objects);
    Ok((root, objects))
}

/// The root tree id for a snapshot, computed without a store. See
/// [`tree_objects`] for why this exists.
pub fn root_tree_id(files: &FileMap) -> Result<ObjectId> {
    Ok(tree_objects(files)?.0)
}
