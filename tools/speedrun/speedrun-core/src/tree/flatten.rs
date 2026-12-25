//! A stored tree back to a flat file map.

use super::{FileMap, Objects};
use crate::error::Result;
use crate::object::Mode;
use crate::store::Store;
use crate::ObjectId;

pub trait FlattenTree: Store + Sized {
    /// Flatten a tree back into a snapshot map.
    /// # Errors
    /// Fails when the store cannot read or write an object.
    fn flatten_tree(&mut self, tree: &ObjectId, prefix: &str, out: &mut FileMap) -> Result<()> {
        for e in self.tree_entries(tree)? {
            let path = if prefix.is_empty() {
                e.name().clone()
            } else {
                alloc::format!("{prefix}/{}", e.name())
            };
            if e.mode() == Mode::Dir {
                self.flatten_tree(&e.id(), &path, out)?;
            } else {
                out.insert(path, (e.mode(), e.id()));
            }
        }
        Ok(())
    }

    /// The whole tree as a flat snapshot map.
    /// # Errors
    /// Fails when the store cannot read an object.
    fn flatten_root(&mut self, tree: &ObjectId) -> Result<FileMap> {
        let mut out = FileMap::new();
        self.flatten_tree(tree, "", &mut out)?;
        Ok(out)
    }
}

impl<S: Store> FlattenTree for S {}
