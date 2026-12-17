//! A lossless git mirror of a bare speedrun store: every blob, tree,
//! commit and tag exports back to the same git SHA-1.
//!
//! `refs/git` in the store is the truth. The layout on disk is in
//! tools/speedrun/README.md under "The git mirror".

mod atomic;
mod catfile;
mod commit;
mod export;
mod exporter;
mod gitdir;
mod head;
mod import;
mod importer;
mod maps;
mod pack;
mod refs;
mod sha;
mod tree;
mod workspaces;

use std::fs;
use std::path::Path;

use speedrun_core::hash::ObjectId;

use crate::error::Result;
use crate::prelude::*;

use head::Head;
use refs::StoreRefs;

/// A bare store that mirrors a git repository.
pub(crate) struct Mirror<'a> {
    common: &'a Path,
}

/// What a run did, for the caller's log line.
#[derive(Debug, Default)]
pub(crate) struct Report {
    pub refs: usize,
    pub objects: usize,
    pub refs_changed: usize,
}

impl Report {
    /// One line for a person and one for the log.
    pub(crate) fn tell(&self, verb: &str) {
        tracing::info!(
            refs = self.refs,
            objects = self.objects,
            changed = self.refs_changed,
            "mirror {verb}"
        );
        out!(
            "{verb}ed {} object(s), {} ref(s), {} changed",
            self.objects,
            self.refs,
            self.refs_changed
        );
    }
}

/// Proof that `git/lock` is held, for the life of the value.
pub(crate) struct Lock(fs::File);

impl Drop for Lock {
    fn drop(&mut self) {
        let _ = self.0.unlock();
    }
}

impl<'a> Mirror<'a> {
    pub(crate) fn new(common: &'a Path) -> Mirror<'a> {
        Mirror { common }
    }

    /// Create the bare store (idempotent).
    pub(crate) fn init(&self) -> Result<()> {
        self.common.init_common()?;
        fs::create_dir_all(self.common.join("refs/git"))?;
        fs::create_dir_all(self.common.join("git"))?;
        Ok(())
    }

    /// Wait for and hold `git/lock`.
    pub(crate) fn lock(&self) -> Result<Lock> {
        fs::create_dir_all(self.common.join("git"))?;
        let file = fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(self.common.join("git/lock"))?;
        file.lock()?;
        Ok(Lock(file))
    }

    /// Every speedrun id the mirror's refs and HEAD hold, as gc and
    /// verify roots.
    pub(crate) fn roots(&self) -> Result<Vec<ObjectId>> {
        let mut out: Vec<ObjectId> = StoreRefs::new(self.common).all()?.into_values().collect();
        if let Some(Head::Detached(id)) = Head::read(self.common) {
            out.push(id);
        }
        Ok(out)
    }
}
