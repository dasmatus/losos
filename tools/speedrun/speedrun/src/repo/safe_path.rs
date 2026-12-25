//! Where a checkout may write or delete: inside the worktree only, through
//! real folders. A symlinked folder, a `..` or speedrun's own folders refuse,
//! so a peer's tree cannot reach a file outside the working copy.

use super::Repo;
use crate::error::{Fail, Result};
use speedrun_core::names::NameSet;
use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

/// Top-level names the worktree keeps for speedrun itself.
#[derive(Clone, Copy)]
pub(crate) enum ReservedName {
    Meta,
    Workspaces,
}

impl NameSet for ReservedName {
    fn all() -> &'static [Self] {
        &[Self::Meta, Self::Workspaces]
    }

    fn name(self) -> &'static str {
        match self {
            Self::Meta => ".speedrun",
            Self::Workspaces => ".workspaces",
        }
    }
}

/// A tree path as a checkout sees it.
pub(crate) trait CheckoutPath {
    /// The path, when every part is a plain name and the first is not reserved.
    /// # Errors
    /// Fails on any other path.
    fn plain_checkout_path(&self) -> Result<&Path>;
}

impl CheckoutPath for str {
    fn plain_checkout_path(&self) -> Result<&Path> {
        let path = Path::new(self);
        let plain = path.components().all(|c| matches!(c, Component::Normal(_)));
        let first = self.split('/').next().unwrap_or_default();
        if self.is_empty() || !plain || ReservedName::contains(first) {
            return Err(Fail::new(
                "speedrun::checkout",
                format!("refusing to check out {self:?}: not a plain path in the worktree"),
            ));
        }
        Ok(path)
    }
}

impl Repo {
    /// Make `rel`'s parent folders and return its full path. Each parent
    /// must be a real folder; one already checked is in `checked`.
    pub(crate) fn real_dirs_to(
        &self,
        rel: &str,
        checked: &mut BTreeSet<PathBuf>,
    ) -> Result<PathBuf> {
        let path = rel.plain_checkout_path()?;
        let mut dir = self.root().clone();
        for part in path.parent().into_iter().flat_map(Path::components) {
            dir.push(part);
            if checked.contains(&dir) {
                continue;
            }
            match fs::symlink_metadata(&dir) {
                Ok(md) if md.is_dir() => {}
                Ok(_) => {
                    return Err(Fail::new(
                        "speedrun::checkout",
                        format!(
                            "refusing to check out {rel:?}: {} is not a real folder",
                            dir.display()
                        ),
                    ))
                }
                Err(e) if e.kind() == ErrorKind::NotFound => fs::create_dir(&dir)?,
                Err(e) => return Err(e.into()),
            }
            checked.insert(dir.clone());
        }
        Ok(self.root().join(path))
    }

    /// Whether `rel` may be deleted: a plain path whose parents are all real folders.
    pub(crate) fn inside_real_dirs(&self, rel: &str) -> bool {
        let Ok(path) = rel.plain_checkout_path() else {
            return false;
        };
        let mut dir = self.root().clone();
        path.parent()
            .into_iter()
            .flat_map(Path::components)
            .all(|part| {
                dir.push(part);
                fs::symlink_metadata(&dir).is_ok_and(|md| md.is_dir())
            })
    }
}
