//! Nested tree objects from a flat file map.

use super::FileMap;
use crate::error::{Error, Result};
use crate::object::{EntryName, Mode, Object, TreeEntry};
use crate::store::Store;
use crate::ObjectId;
use alloc::{string::ToString, vec::Vec};

pub(crate) trait TreePath {
    fn valid_path(&self) -> Result<()>;
}

impl TreePath for str {
    fn valid_path(&self) -> Result<()> {
        if self.is_empty() || self.starts_with('/') || self.ends_with('/') {
            return Err(Error::InvalidPath(self.to_string()));
        }
        for part in self.split('/') {
            if part.check_entry_name().is_err() {
                return Err(Error::InvalidPath(self.to_string()));
            }
        }
        Ok(())
    }
}

pub trait BuildTree: Store + Sized {
    /// Build nested tree objects from a flat snapshot and return the root.
    /// # Errors
    /// Fails when the store cannot read or write an object.
    fn build_tree(&mut self, files: &FileMap) -> Result<ObjectId> {
        let (root, objects) = files.tree_objects()?;
        for (_, obj) in &objects {
            self.put(obj)?;
        }
        Ok(root)
    }
}

impl<S: Store> BuildTree for S {}

pub trait FileMapTree {
    /// Every tree of the map hashed without a store, built from borrowed
    /// slices of the sorted map: the root id and the objects in post-order.
    /// # Errors
    /// Fails on a path the map cannot nest into trees.
    fn tree_objects(&self) -> Result<(ObjectId, Vec<(ObjectId, Object)>)>;

    /// The root tree id for a snapshot, computed without a store. See
    /// [`tree_objects`] for why this exists.
    /// # Errors
    /// Fails on a path the map cannot nest into trees.
    fn root_tree_id(&self) -> Result<ObjectId>;
}

impl FileMapTree for FileMap {
    fn tree_objects(&self) -> Result<(ObjectId, Vec<(ObjectId, Object)>)> {
        for p in self.keys() {
            p.valid_path()?;
        }
        let items: Vec<TreeItem<'_>> = self
            .iter()
            .map(|(p, (mode, id))| TreeItem {
                path: p.as_str(),
                mode: *mode,
                id: *id,
            })
            .collect();
        let mut objects = Vec::new();
        let root = items.build_range(0, &mut objects);
        Ok((root, objects))
    }

    fn root_tree_id(&self) -> Result<ObjectId> {
        Ok(self.tree_objects()?.0)
    }
}

/// One file of a map being built into trees, borrowed from the map.
pub(crate) struct TreeItem<'a> {
    path: &'a str,
    mode: Mode,
    id: ObjectId,
}

/// Building the trees of a sorted run of items.
pub(crate) trait BuildRange {
    /// The tree of these items below `offset`, its subtrees into `objects`.
    fn build_range(&self, offset: usize, objects: &mut Vec<(ObjectId, Object)>) -> ObjectId;
}

impl BuildRange for [TreeItem<'_>] {
    fn build_range(&self, offset: usize, objects: &mut Vec<(ObjectId, Object)>) -> ObjectId {
        let mut entries: Vec<TreeEntry> = Vec::new();
        let mut i = 0;
        while i < self.len() {
            let rest = &self[i].path[offset..];
            let head = rest.split('/').next().unwrap_or("");
            if !rest.contains('/') {
                entries.push(
                    TreeEntry::build()
                        .name(head.to_string())
                        .mode(self[i].mode)
                        .id(self[i].id)
                        .done(),
                );
                i += 1;
                continue;
            }
            let prefix = alloc::format!("{head}/");
            let mut j = i + 1;
            while j < self.len() && self[j].path[offset..].starts_with(&prefix) {
                j += 1;
            }
            let sub_id = self[i..j].build_range(offset + head.len() + 1, objects);
            entries.push(
                TreeEntry::build()
                    .name(head.to_string())
                    .mode(Mode::Dir)
                    .id(sub_id)
                    .done(),
            );
            i = j;
        }
        entries.sort_by(|a, b| a.name().cmp(b.name()));
        let tree = Object::Tree(entries);
        let id = tree.id();
        objects.push((id, tree));
        id
    }
}
