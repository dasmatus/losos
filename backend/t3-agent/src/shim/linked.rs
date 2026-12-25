//! The git folder of a worktree or a submodule, which lies elsewhere.

use std::fs;
use std::path::{Path, PathBuf};

use super::plain::Plain;

/// A git folder that a `.git` file leads to and that leads back to it.
///
/// An agent can write any path into the `.git` file of its project. It
/// cannot write the way back into a folder it has no part in, so without
/// one the folder is not shared.
pub(crate) struct Linked {
    own: PathBuf,
    common: PathBuf,
}

impl Linked {
    /// What the `.git` file of the working tree `top` leads to.
    pub(crate) fn find(top: &Path) -> Option<Self> {
        let text = Plain::text(&top.join(".git"))?;
        let place = text.strip_prefix("gitdir:")?.trim();
        let own = fs::canonicalize(top.join(place)).ok()?;
        match Plain::text(&own.join("commondir")) {
            Some(common) => Self::worktree(top, own, common.trim()),
            None => Self::submodule(top, own),
        }
    }

    /// Git keeps a worktree's own folder in `worktrees` of the repository's,
    /// with the place of its `.git` file in `gitdir`.
    fn worktree(top: &Path, own: PathBuf, common: &str) -> Option<Self> {
        let common = fs::canonicalize(own.join(common)).ok()?;
        let back = Plain::text(&own.join("gitdir"))?;
        let back = fs::canonicalize(own.join(back.trim())).ok()?;
        let holds = own.parent() == Some(&common.join("worktrees"));
        (holds && back == top.join(".git")).then_some(Self { own, common })
    }

    /// A submodule's git folder has the working tree in its settings.
    fn submodule(top: &Path, own: PathBuf) -> Option<Self> {
        let settings = Plain::text(&own.join("config"))?;
        let back = settings.lines().find_map(|line| {
            let (name, value) = line.split_once('=')?;
            (name.trim() == "worktree").then(|| value.trim().trim_matches('"'))
        })?;
        let back = fs::canonicalize(own.join(back)).ok()?;
        let common = own.clone();
        (back == top).then_some(Self { own, common })
    }

    /// Its own folder, with the index.
    pub(crate) fn own(&self) -> &Path {
        &self.own
    }

    /// The repository's folder, with the objects.
    pub(crate) fn common(&self) -> &Path {
        &self.common
    }
}
