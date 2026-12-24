//! Whether SQLite still works on a file. The two must never have one file
//! open together: each keeps its own index of the log, and the one that
//! closes last writes the other's rows away.

use crate::beside::Beside;
use crate::{Error, Result};
use rustix::fs::{fcntl_lock, FlockOperation};
use rustix::io::Errno;
use std::fs::{self, File};
use std::io;
use std::path::Path;
use std::time::{Duration, Instant};

/// A file another process may have open.
pub(crate) struct Idle<'path>(pub(crate) &'path Path);

impl Idle<'_> {
    /// Wait until no other process has the file open, and keep them out
    /// while what this returns is open. SQLite holds a lock on a file in WAL
    /// mode as long as it is open, and so does a service that does not share.
    pub(crate) fn hold(&self, wait: Duration) -> Result<File> {
        self.refuse_journal()?;
        let tables = File::options().read(true).write(true).open(self.0)?;
        let start = Instant::now();
        loop {
            match fcntl_lock(&tables, FlockOperation::NonBlockingLockExclusive) {
                Ok(()) => return Ok(tables),
                Err(Errno::ACCESS | Errno::AGAIN) if start.elapsed() < wait => {
                    std::thread::sleep(Duration::from_millis(20));
                }
                Err(Errno::ACCESS | Errno::AGAIN) => {
                    let why =
                        "another program has it open: SQLite, or a service without Open::shared";
                    return Err(Error::Busy(format!("{}: {why}", self.0.display())));
                }
                Err(other) => return Err(io::Error::from(other).into()),
            }
        }
    }

    /// A change SQLite was cut off in lies in a journal this engine does
    /// not read. SQLite clears the journal's first bytes when it is done.
    fn refuse_journal(&self) -> Result<()> {
        let journal = Beside::of(self.0).named("-journal");
        if fs::metadata(&journal).is_ok_and(|found| found.len() > 0) {
            let why = "SQLite was cut off in a change (-journal); open it with SQLite once";
            return Err(Error::file(self.0, why));
        }
        Ok(())
    }
}
