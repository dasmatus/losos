//! Walking and handing over a project tree that root made.

use std::os::unix::fs::{lchown, PermissionsExt};
use std::path::Path;

/// A tree of files on disk.
pub struct Tree;

impl Tree {
    /// Every file under `root`, relative to it.
    ///
    /// # Errors
    /// A folder under `root` that cannot be read.
    pub fn walk(root: &Path) -> std::io::Result<Vec<String>> {
        let mut out = Vec::new();
        let mut stack = vec![root.to_path_buf()];
        while let Some(dir) = stack.pop() {
            let entries = match std::fs::read_dir(&dir) {
                Ok(e) => e,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                Err(e) => return Err(e),
            };
            for entry in entries {
                let entry = entry?;
                let kind = entry.file_type()?;
                if kind.is_dir() {
                    stack.push(entry.path());
                } else if kind.is_file() {
                    if let Ok(rel) = entry.path().strip_prefix(root) {
                        out.push(rel.to_string_lossy().into_owned());
                    }
                }
            }
        }
        out.sort();
        Ok(out)
    }

    /// Give `path` and everything under it to `uid`, closed to everyone
    /// else. Only for a tree in root's own directory.
    pub(super) fn own_tree(path: &Path, uid: u32) -> std::io::Result<()> {
        let meta = std::fs::symlink_metadata(path)?;
        if meta.file_type().is_symlink() {
            return Ok(());
        }
        lchown(path, Some(uid), Some(uid))?;
        // A file keeps its owner's execute bit, which a chart can ask for.
        let mode = if meta.is_dir() || meta.permissions().mode() & 0o100 != 0 {
            0o700
        } else {
            0o600
        };
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))?;
        if meta.is_dir() {
            for entry in std::fs::read_dir(path)? {
                Self::own_tree(&entry?.path(), uid)?;
            }
        }
        Ok(())
    }
}
