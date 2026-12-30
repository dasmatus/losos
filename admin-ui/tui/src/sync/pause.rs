//! Pausing: the folder stays wanted, and nothing is synced until the person
//! goes on. A mark in the folder's record says it, so every program that
//! syncs the folder heeds it, and it outlives them.

use std::fs;

use super::base::Base;
use super::folder::Folder;
use super::pass::Pass;
use crate::problem::{Problem, Result};
use crate::tr;

impl Folder {
    /// Whether the person paused it. It stays wanted, and paused until they
    /// go on with it.
    #[must_use]
    pub fn paused(&self) -> bool {
        self.state().join("paused").exists()
    }

    /// Pause it or go on. Whatever syncs it now stops after the file it is at.
    ///
    /// # Errors
    /// When the record cannot be written.
    pub fn pause(&self, on: bool) -> Result<()> {
        let mark = self.state().join("paused");
        let done = if on {
            fs::create_dir_all(self.state()).and_then(|()| fs::write(mark, ""))
        } else {
            Folder::gone(fs::remove_file(mark))
        };
        done.map_err(|error| Problem::new("losos::sync::folder", error.to_string()))
    }

    /// A file that was not there is as good as one just removed.
    pub(super) fn gone(removed: std::io::Result<()>) -> std::io::Result<()> {
        removed.or_else(|error| match error.kind() {
            std::io::ErrorKind::NotFound => Ok(()),
            _ => Err(error),
        })
    }
}

impl Pass<'_> {
    /// Go on with the pass unless it was paused meanwhile. Then what was done
    /// so far, `base`, is kept.
    pub(super) fn unpaused(&self, base: &Base) -> Result<()> {
        if !self.folder().paused() {
            return Ok(());
        }
        base.save(self.folder().state())
            .map_err(|error| Pass::disk(&error))?;
        let said = tr!("tui.sync.paused");
        Err(Problem::new("losos::sync::paused", said))
    }
}
