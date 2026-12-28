//! Taking over a file SQLite wrote. The format is the same, so the rows
//! stay where they are; the old file is kept beside it first, and the
//! engine's reading of it is checked before anything is written.

use crate::beside::Beside;
use crate::idle::Idle;
use crate::kept::Kept;
use crate::{Open, Result};
use std::fs::{self, File};
use std::io::Write as _;
use std::path::Path;

/// What [`Open::carry`] found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Carried {
    /// No file yet; the service makes one.
    New,
    /// An older build's file, checked, with a copy kept as
    /// `<file>.before-turso`.
    Over,
    /// Done at an earlier start.
    Already,
}

impl Open {
    /// Take the file at `path` over, once. Every program that writes to it
    /// calls this first; one does the work and the others wait.
    ///
    /// # Errors
    /// No room for the copy, SQLite still at work, or a file refused.
    pub fn carry(&self, path: &Path) -> Result<Carried> {
        let name = Beside::of(path).named(".turso");
        if fs::metadata(&name).is_ok_and(|mark| mark.len() > 0) {
            return Ok(Carried::Already);
        }
        Self::refuse_kinds(path)?;
        // The mark is the lock too: empty until the work is done.
        let mut mark = File::options().create(true).append(true).open(&name)?;
        mark.lock()?;
        if mark.metadata()?.len() > 0 {
            return Ok(Carried::Already);
        }
        let found = path.exists();
        if found {
            // Nobody else here opens the file and, by closing it, gives up
            // the lock that keeps SQLite out until the copy is whole.
            let turn = Beside::of(path).folder()?;
            turn.lock()?;
            Beside::of(path).give_back()?;
            let tables = Idle::new(path).hold(self.patience())?;
            Kept::keep(&tables, path)?;
            drop((tables, turn));
            let look = Self::new().read_only().wait(self.patience());
            look.at(path)?.check(path)?;
            Beside::of(path).give_back()?;
        }
        mark.write_all(b"turso\n")?;
        mark.sync_all()?;
        Beside::of(path).folder()?.sync_all()?;
        Ok(if found { Carried::Over } else { Carried::New })
    }

    /// Look at the file before anything is made beside it. Others in this
    /// program wait, since closing it gives their locks up as well.
    fn refuse_kinds(path: &Path) -> Result<()> {
        let turn = Beside::of(path).folder()?;
        turn.lock()?;
        Idle::new(path).refuse_kept_here()?;
        if path.exists() {
            Self::refuse_shrinking(&File::open(path)?, path)?;
        }
        Ok(())
    }
}
