//! Where a repository's history really lives: a speedrun store,
//! `<name>.speedrun` beside the `<name>.git` git clients read, which is
//! speedrun's export of it, SHA-1 for SHA-1. Git writes reach the store
//! through a hook or [`Stores::import_later`]; speedrun pushes reach git
//! through `speedrun serve receive --git-dir`.

mod hook;
mod reconcile;

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::Config;

/// The speedrun stores of a server's repositories.
pub(crate) struct Stores<'a>(pub &'a Config);

/// Which way `speedrun mirror` copies.
#[derive(Clone, Copy)]
enum Direction {
    /// From the `.git` into the store.
    Import,
    /// From the store into the `.git`, creating it when missing.
    Export,
}

impl Direction {
    fn verb(self) -> &'static str {
        match self {
            Direction::Import => "import",
            Direction::Export => "export",
        }
    }
}

impl Stores<'_> {
    /// `<name>.git` → `<name>.speedrun`.
    pub(crate) fn beside(git_dir: &Path) -> PathBuf {
        let name = git_dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned());
        let name = name.unwrap_or_default();
        let base = name.strip_suffix(".git").unwrap_or(&name);
        git_dir.with_file_name(format!("{base}.speedrun"))
    }

    /// The store goes where its repository goes.
    pub(crate) fn rename(from: &Path, to: &Path) {
        let (a, b) = (Self::beside(from), Self::beside(to));
        if a.exists() {
            if let Err(e) = std::fs::rename(&a, &b) {
                tracing::warn!(store = %a.display(), error = ?e, "the speedrun store stayed under the old name");
            }
        }
    }

    /// And is deleted with it.
    pub(crate) fn remove(git_dir: &Path) {
        let store = Self::beside(git_dir);
        if store.exists() {
            if let Err(e) = std::fs::remove_dir_all(&store) {
                tracing::warn!(store = %store.display(), error = ?e, "the speedrun store stayed");
            }
        }
    }

    /// `PATH` for speedrun: the directory of the server's git first.
    pub(crate) fn tool_path(&self) -> String {
        let rest = std::env::var("PATH").unwrap_or_default();
        match self.0.git.parent().filter(|p| !p.as_os_str().is_empty()) {
            Some(bin) => format!("{}:{rest}", bin.display()),
            None => rest,
        }
    }

    fn mirror(&self, direction: Direction, git_dir: &Path) -> anyhow::Result<String> {
        let Some(speedrun) = self.0.speedrun.as_ref() else {
            return Ok(String::new());
        };
        let verb = direction.verb();
        let out = Command::new(speedrun)
            .args(["mirror", verb, "--store"])
            .arg(Self::beside(git_dir))
            .arg(git_dir)
            .env("RUST_LOG", "error")
            .env("PATH", self.tool_path())
            .stdin(Stdio::null())
            .output()?;
        if !out.status.success() {
            let why = String::from_utf8_lossy(&out.stderr);
            anyhow::bail!(
                "speedrun mirror {verb} {} failed: {}",
                git_dir.display(),
                why.trim()
            );
        }
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    }

    /// Bring the store in line with the `.git` (after a write git made
    /// without the hook, such as a clone put in place).
    pub(crate) fn import(&self, git_dir: &Path) -> anyhow::Result<String> {
        self.mirror(Direction::Import, git_dir)
    }

    /// [`Stores::import`] on a thread of its own, for a push that should
    /// not wait; the store's lock orders it with anything else.
    pub(crate) fn import_later(&self, git_dir: &Path) {
        if self.0.speedrun.is_none() {
            return;
        }
        let config = self.0.clone();
        let git_dir = git_dir.to_path_buf();
        std::thread::spawn(move || {
            if let Err(e) = Stores(&config).import(&git_dir) {
                tracing::error!(repo = %git_dir.display(), error = %e, "a push did not reach the speedrun store; the next start retries");
            }
        });
    }

    /// Bring the `.git` in line with the store, creating it when missing.
    pub(crate) fn export(&self, git_dir: &Path) -> anyhow::Result<String> {
        self.mirror(Direction::Export, git_dir)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_store_sits_beside_its_repository() {
        assert_eq!(
            Stores::beside(Path::new("/r/matus/notes.git")),
            Path::new("/r/matus/notes.speedrun")
        );
        assert_eq!(
            Stores::beside(Path::new("/r/matus/notes.wiki.git")),
            Path::new("/r/matus/notes.wiki.speedrun")
        );
    }
}
