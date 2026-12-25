//! Whether SQLite still works on a file. The two must never have one file
//! open together: each keeps its own index of the log, and the one that
//! closes last writes the other's rows away.

use crate::beside::Beside;
use crate::{Error, Result};
use rustix::fs::{fcntl_lock, FlockOperation};
use rustix::io::Errno;
use std::fs::{self, File};
use std::io::{self, Read as _};
use std::os::unix::fs::MetadataExt as _;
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
        if self.is_open_here() {
            let why = "this program has it open; Open::shared there lets it be copied";
            return Err(Error::file(self.0, why));
        }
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

    /// Whether this process has the file open. Closing any descriptor of a
    /// file gives up the locks a process has on it, the engine's too, so
    /// such a file must not be opened here a second time just to look.
    pub(crate) fn is_open_here(&self) -> bool {
        let Ok(this) = fs::metadata(self.0) else {
            return false;
        };
        fs::read_dir("/proc/self/fd").is_ok_and(|open| {
            open.flatten()
                .filter_map(|one| fs::metadata(one.path()).ok())
                .any(|one| (one.dev(), one.ino()) == (this.dev(), this.ino()))
        })
    }

    /// A change SQLite was cut off in lies in a journal this engine does
    /// not read. A finished one is empty, or starts with zeros.
    fn refuse_journal(&self) -> Result<()> {
        let mut start = [0; 8];
        let journal = File::open(Beside::of(self.0).named("-journal"));
        let read = journal.and_then(|mut found| found.read_exact(&mut start));
        if read.is_ok() && start != [0; 8] {
            let why = "SQLite was cut off in a change (-journal); open it with SQLite once";
            return Err(Error::file(self.0, why));
        }
        Ok(())
    }
}
