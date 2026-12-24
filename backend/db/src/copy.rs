//! A copy of a file of tables as it stands at one moment, taken while its
//! service runs. The engine's own `VACUUM INTO` can show a later table newer
//! than an earlier one while another process writes. So the bytes are taken
//! while nobody may write, and the engine's command runs on them.

use crate::beside::Beside;
use crate::idle::Idle;
use crate::{Error, Open, Result};
use std::fs::{self, File};
use std::io;
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

impl Open {
    /// Copy the file at `from`, as it stands now, to a new file at `to`, and
    /// check the copy. Writers wait while the bytes are read.
    ///
    /// # Errors
    /// The engine's, a file at `to` already, or damage found in the copy.
    pub fn copy(&self, from: &Path, to: &Path) -> Result<()> {
        let bytes = Bytes(Beside::of(to).named(".bytes"));
        if to.exists() {
            return Err(Error::file(to, "there already"));
        }
        // A copy that was cut short may have left some.
        bytes.clear();
        self.take(from, &bytes)?;
        let source = Self::new().read_only().at(&bytes.0)?;
        source.copy_to(to)?;
        Self::new().read_only().at(to)?.check(to)
    }

    /// Take the bytes while nobody writes.
    fn take(&self, from: &Path, bytes: &Bytes) -> Result<()> {
        let turn = Beside::of(from).folder()?;
        turn.lock()?;
        if !Beside::of(from).named("-tshm").exists() {
            // Nobody shares the file, and nobody can start to.
            let wait = self.patience().min(Duration::from_secs(5));
            return bytes.read(&Idle(from).hold(wait)?, from);
        }
        drop(turn);
        let tables = File::open(from)?;
        let writer = self.clone().shared().at(from)?;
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

    /// A new file nobody else can read.
    fn private(path: &Path) -> Result<File> {
        let mut new = File::options();
        Ok(new.write(true).create_new(true).mode(0o600).open(path)?)
    }

    fn clear(&self) {
        for ending in ["", "-wal"] {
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
