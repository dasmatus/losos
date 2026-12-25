//! The seed's two places on disk: waiting for an owner, or under their name.

use super::{cloned, State};
use losos_forge_core::seed::{Copies, Place};
use std::path::{Path, PathBuf};

pub(super) struct OnDisk<'a> {
    pub(super) state: &'a State,
    pub(super) pending: PathBuf,
    /// Under the first person's name; `None` while there is nobody.
    pub(super) dest: Option<PathBuf>,
}

impl OnDisk<'_> {
    /// Which copies are there.
    pub(super) fn copies(&self) -> Copies {
        Copies {
            waiting: cloned(&self.pending),
            owned: self.dest.as_deref().map(cloned),
        }
    }

    /// Clone `url` to `place`.
    pub(super) fn fetch(&self, url: &str, place: Place) -> anyhow::Result<()> {
        let target = match (&self.dest, place) {
            (Some(dest), Place::Owner) => dest,
            _ => &self.pending,
        };
        tracing::info!(from = url, to = %target.display(), "cloning dasmatus/losos");
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        if target.exists() {
            let _ = std::fs::remove_dir_all(target);
        }
        self.state.git.clone_bare_from(url, target)
    }

    /// Put the waiting clone at `dest`, its owner's.
    pub(super) fn move_in(&self, dest: &Path) -> anyhow::Result<()> {
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::rename(&self.pending, dest)?;
        // Moved in from outside `repositories/`, where the hook does not
        // reach: its speedrun store is made now.
        let stores = crate::forge::store::Stores(&self.state.config);
        if let Err(error) = stores.import(dest) {
            tracing::warn!(error = %error, "the seed's speedrun store waits for the next start");
        }
        Ok(())
    }
}
