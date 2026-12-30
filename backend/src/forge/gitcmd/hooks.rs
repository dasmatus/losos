//! The hooks a repository came with.

use super::Git;
use std::path::Path;

impl Git {
    /// Take out every hook but git's own `*.sample` files. Hooks that call
    /// a binary that is not here would refuse every push.
    pub(crate) fn clear_hooks(repo: &Path) -> std::io::Result<()> {
        let Ok(entries) = std::fs::read_dir(repo.join("hooks")) else {
            return Ok(());
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|kind| kind == "sample") {
                continue;
            }
            if entry.file_type()?.is_dir() {
                std::fs::remove_dir_all(&path)?;
            } else {
                std::fs::remove_file(&path)?;
            }
        }
        Ok(())
    }
}
