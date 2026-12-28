//! What a share covers: one file, or a folder and all below it.

use crate::collab::{FileId, FileInfo};
use alloc::vec;
use alloc::vec::Vec;

/// The shared file or folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(new)]
pub struct Tree {
    root: FileId,
    folder: bool,
}

impl Tree {
    /// Whether `file` is the shared file or inside the shared folder, at
    /// most 64 folders down; `parent` finds the folder a file is in.
    #[must_use]
    pub fn holds(&self, file: FileId, parent: impl Fn(FileId) -> Option<FileId>) -> bool {
        if file == self.root {
            return true;
        }
        if !self.folder {
            return false;
        }
        let mut at = file;
        for _ in 0..64 {
            match parent(at) {
                Some(above) if above == self.root => return true,
                Some(above) => at = above,
                None => return false,
            }
        }
        false
    }

    /// The shared file, or the folder and what is below it, up to about
    /// 10,000 files; `list` reads a folder.
    #[must_use]
    pub fn files(&self, list: impl Fn(FileId) -> Vec<FileInfo>) -> Vec<FileId> {
        let mut out = vec![self.root];
        if !self.folder {
            return out;
        }
        let mut todo = vec![self.root];
        while let Some(folder) = todo.pop() {
            if out.len() > 10_001 {
                break;
            }
            for child in list(folder) {
                if child.folder() {
                    todo.push(*child.id());
                }
                out.push(child.into_id());
            }
        }
        out
    }
}
