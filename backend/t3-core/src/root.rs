//! One folder that a session keeps in step between the edge and a box.

use alloc::collections::BTreeSet;
use alloc::string::{String, ToString as _};
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use crate::{Broken, FilePath};

/// What a folder is, which decides what is left out of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Sort {
    /// A project's working tree.
    Project,
    /// The git folder a worktree shares with its repository.
    Git,
    /// An agent's own folder.
    Agent,
    /// Not a folder but one file, such as `~/.claude.json`.
    File,
}

/// One folder, or one file, that is kept in step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Root {
    path: FilePath,
    sort: Sort,
    kept: BTreeSet<String>,
}

/// How a [`Root`] is written in its frame.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    path: String,
    sort: Sort,
    kept: BTreeSet<String>,
}

impl Root {
    /// The folder at `path`.
    #[must_use]
    pub fn new(path: FilePath, sort: Sort) -> Self {
        Self {
            path,
            sort,
            kept: BTreeSet::new(),
        }
    }

    /// Without leaving out these folders, relative to this one: git tracks
    /// files in them, so a missing one would read as a deletion.
    #[must_use]
    pub fn keeping(mut self, folders: impl IntoIterator<Item = String>) -> Self {
        self.kept.extend(folders);
        self
    }

    /// Where it is.
    #[must_use]
    pub fn path(&self) -> &FilePath {
        &self.path
    }

    /// What it is.
    #[must_use]
    pub fn sort(&self) -> Sort {
        self.sort
    }

    pub(crate) fn pack(&self) -> Result<Vec<u8>, Broken> {
        let written = Written {
            path: core::str::from_utf8(self.path.bytes())
                .map_err(|_| Broken::Folder(self.path.shown()))?
                .to_string(),
            sort: self.sort,
            kept: self.kept.clone(),
        };
        serde_json::to_vec(&written).map_err(|_| Broken::Unreadable)
    }

    pub(crate) fn unpack(body: &[u8]) -> Result<Self, Broken> {
        let written: Written = serde_json::from_slice(body).map_err(|_| Broken::Unreadable)?;
        Ok(Self::new(FilePath::new(written.path)?, written.sort).keeping(written.kept))
    }

    /// Whether `inside`, a path in this folder, is not kept in step.
    pub(crate) fn skips(&self, inside: &[u8], folder: bool) -> bool {
        let parts: Vec<&[u8]> = inside.split(|byte| *byte == b'/').collect();
        let name = parts.last().copied().unwrap_or_default();
        let git = parts.iter().position(|part| *part == b".git");
        if name.starts_with(b".losos-t3-") {
            return true;
        }
        let in_git = self.sort == Sort::Git
            || git.is_some_and(|at| at + 1 < parts.len())
            || self.path.parts().any(|part| part == b".git");
        if in_git {
            // A branch may be called `target`, so no other name counts here.
            return name.ends_with(b".lock");
        }
        if self.sort == Sort::Agent && Self::is_private(&parts) {
            return true;
        }
        let folders = if folder { parts.len() } else { parts.len() - 1 };
        (1..=folders).any(|count| Self::is_spare(parts[count - 1]) && !self.keeps(&parts[..count]))
    }

    fn keeps(&self, parts: &[&[u8]]) -> bool {
        let path = parts.join(&b'/');
        core::str::from_utf8(&path).is_ok_and(|path| self.kept.contains(path))
    }

    /// Folders that are made again from what is around them.
    pub(crate) fn is_spare(name: &[u8]) -> bool {
        matches!(
            name,
            b"node_modules" | b"target" | b".venv" | b"__pycache__" | b".cache"
        )
    }

    /// What an agent keeps for one machine only: its locks, logs and scratch
    /// folders, Codex's databases (made again from its transcripts), and
    /// `SQLite`'s shared memory.
    fn is_private(parts: &[&[u8]]) -> bool {
        let scratch = matches!(
            parts.first().copied().unwrap_or_default(),
            b"tmp" | b".tmp" | b"log" | b"debug"
        );
        let name = parts.last().copied().unwrap_or_default();
        let database = name.windows(7).any(|part| part == b".sqlite");
        scratch || database || name.ends_with(b".lock") || name.ends_with(b"-shm")
    }
}
