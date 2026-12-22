//! The files inside `.git` that a cut-off write left at zero length.

use anyhow::Context;
use std::path::{Path, PathBuf};

/// Files Git never leaves empty, found empty.
pub(super) struct Emptied(Vec<PathBuf>);

impl Emptied {
    /// Those in `git_dir`: its own state files, every object and every ref.
    pub(super) fn under(git_dir: &Path) -> anyhow::Result<Self> {
        let mut found = Self(Vec::new());
        for file in ["HEAD", "config", "index", "packed-refs", "shallow"] {
            found.note(git_dir.join(file));
        }
        for dir in ["objects", "refs"] {
            found.walk(&git_dir.join(dir))?;
        }
        Ok(found)
    }

    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(super) fn remove(self) -> anyhow::Result<()> {
        for file in self.0 {
            std::fs::remove_file(&file)
                .with_context(|| format!("removing the empty {}", file.display()))?;
        }
        Ok(())
    }

    fn walk(&mut self, dir: &Path) -> anyhow::Result<()> {
        let entries = match std::fs::read_dir(dir) {
            Ok(entries) => entries,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(e).with_context(|| format!("reading {}", dir.display())),
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                self.walk(&entry.path())?;
            } else if !name.starts_with("tmp_") && !Self::may_be_empty(&name) {
                self.note(entry.path());
            }
        }
        Ok(())
    }

    /// Locks and `.keep` marks are empty in a repository that is whole.
    fn may_be_empty(name: &str) -> bool {
        [".lock", ".keep", ".promisor"]
            .iter()
            .any(|end| name.ends_with(end))
    }

    fn note(&mut self, file: PathBuf) {
        if file.metadata().is_ok_and(|meta| meta.len() == 0) {
            self.0.push(file);
        }
    }
}
