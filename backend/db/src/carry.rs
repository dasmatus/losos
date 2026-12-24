//! Taking over a file SQLite wrote. The format is the same, so the rows
//! stay where they are; the old file is kept beside it first, and the
//! engine's reading of it is checked before anything is written.

use crate::beside::Beside;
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
    /// No room to keep the old file, or one [`Open::at`] refuses, left as is.
    pub fn carry(&self, path: &Path) -> Result<Carried> {
        let name = Beside::of(path).named(".turso");
        if fs::metadata(&name).is_ok_and(|mark| mark.len() > 0) {
            return Ok(Carried::Already);
        }
        Self::refuse_shrinking(path)?;
        // The mark is the lock too: empty until the work is done.
        let mut mark = File::options().create(true).append(true).open(&name)?;
        mark.lock()?;
        if mark.metadata()?.len() > 0 {
            return Ok(Carried::Already);
        }
        let found = path.exists();
        if found {
            Beside::of(path).give_back()?;
            Self::keep(path)?;
            self.clone().read_only().at(path)?.check(path)?;
            Beside::of(path).give_back()?;
        }
        mark.write_all(b"turso\n")?;
        mark.sync_all()?;
        Beside::of(path).folder()?.sync_all()?;
        Ok(if found { Carried::Over } else { Carried::New })
    }

    /// Copy the file and its log beside it. Each copy takes its name only
    /// once it is whole.
    fn keep(path: &Path) -> Result<()> {
        let beside = Beside::of(path);
        for (from, to) in [("-wal", ".before-turso-wal"), ("", ".before-turso")] {
            let (from, to) = (beside.named(from), beside.named(to));
            if to.exists() || !from.exists() {
                continue;
            }
            let part = Beside::of(&to).named(".part");
            fs::copy(&from, &part)?;
            File::open(&part)?.sync_all()?;
            fs::rename(&part, &to)?;
        }
        Ok(beside.folder()?.sync_all()?)
    }
}
