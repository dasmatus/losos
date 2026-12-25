//! A copy of a file of tables as it stands at one moment, taken while its
//! service runs. The engine's own `VACUUM INTO` can show a later table newer
//! than an earlier one while another process writes, and stops at a page or
//! a table it cannot read. So the bytes are taken while nobody may write.

use crate::beside::Beside;
use crate::idle::Idle;
use crate::{log::Fold, Error, Open, Result};
use std::fs::{self, File};
use std::io;
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// What a finished copy is like.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Copied {
    /// The engine read all of it and found nothing wrong.
    Whole,
    /// Every byte is there, but the engine cannot vouch for them, and why:
    /// the file is damaged, or has tables of a kind only SQLite reads.
    Unread(String),
}

impl Open {
    /// Copy the file at `from`, as it stands now, to a new file at `to`.
    /// Writers wait while the bytes are read.
    ///
    /// # Errors
    /// The engine's, a file at `to` already, or no room for the copy.
    pub fn copy(&self, from: &Path, to: &Path) -> Result<Copied> {
        if to.exists() {
            return Err(Error::file(to, "there already"));
        }
        let bytes = Bytes(Beside::of(to).named(".bytes"));
        // A copy that was cut short may have left some.
        bytes.clear();
        self.take(from, &bytes)?;
        bytes.fold()?;
        let copied = match Self::new().read_only().at(&bytes.0) {
            Ok(tables) => tables.check(from),
            Err(error) => Err(error),
        };
        // It takes its name only once it is whole.
        fs::rename(&bytes.0, to)?;
        Ok(match copied {
            Ok(()) => Copied::Whole,
            Err(error) => Copied::Unread(error.to_string()),
        })
    }

    /// Take the bytes while nobody writes.
    fn take(&self, from: &Path, bytes: &Bytes) -> Result<()> {
        let turn = Beside::of(from).folder()?;
        turn.lock()?;
        Idle::new(from).refuse_kept_here()?;
        if !Beside::of(from).named("-tshm").exists() {
            // Nobody shares the file, and nobody can start to.
            let wait = self.patience().min(Duration::from_secs(5));
            return bytes.read(&Idle::new(from).hold(wait)?, from);
        }
        drop(turn);
        // Opened after the writer and closed before it, so that closing it
        // gives up nobody's lock.
        let writer = self.clone().shared().at(from)?;
        let tables = File::open(from)?;
        writer.execute_batch("BEGIN IMMEDIATE")?;
        let taken = bytes.read(&tables, from);
        writer.execute_batch("ROLLBACK")?;
        taken
    }
}

/// The bytes of a file and its log, gone again when the copy is made.
struct Bytes(PathBuf);

impl Bytes {
    /// The file first: what a checkpoint moves into it meanwhile is in the
    /// log as well. The caller closes it, since that gives up the lock on it.
    fn read(&self, mut tables: &File, from: &Path) -> Result<()> {
        io::copy(&mut tables, &mut Self::private(&self.0)?)?;
        let log = Beside::of(from).named("-wal");
        if log.exists() {
            let mut kept = Self::private(&Beside::of(&self.0).named("-wal"))?;
            io::copy(&mut File::open(log)?, &mut kept)?;
        }
        Ok(())
    }

    /// Make one file of the two, and see it safely on the disk.
    fn fold(&self) -> Result<()> {
        let tables = File::options().write(true).open(&self.0)?;
        let log = Beside::of(&self.0).named("-wal");
        if log.exists() {
            Fold::into(&tables, &File::open(&log)?)?;
            fs::remove_file(log)?;
        }
        Ok(tables.sync_all()?)
    }

    /// A new file nobody else can read.
    fn private(path: &Path) -> Result<File> {
        let mut new = File::options();
        Ok(new.write(true).create_new(true).mode(0o600).open(path)?)
    }

    fn clear(&self) {
        for ending in ["", "-wal", "-tshm"] {
            // Mostly not there; one that stays does no harm to the copy.
            drop(fs::remove_file(Beside::of(&self.0).named(ending)));
        }
    }
}

impl Drop for Bytes {
    fn drop(&mut self) {
        self.clear();
    }
}
