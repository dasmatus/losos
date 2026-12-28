//! Whether SQLite still works on a file. The two must never have one file
//! open together: each keeps its own index of the log, and the one that
//! closes last writes the other's rows away.

use crate::beside::Beside;
use crate::{Error, Result};
use rustix::fs::{fcntl_lock, FlockOperation};
use rustix::io::Errno;
use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::{self, Read as _};
use std::os::unix::fs::MetadataExt as _;
use std::path::Path;
use std::time::{Duration, Instant};

/// A file another process may have open.
#[derive(losos_fields::Fields)]
#[fields(names(path), new)]
pub(crate) struct Idle<'path>(&'path Path);

impl Idle<'_> {
    /// Wait until no other process has the file open, and keep them out
    /// while what this returns is open. SQLite holds a lock on a file in WAL
    /// mode as long as it is open, and so does a service that does not share.
    pub(crate) fn hold(&self, wait: Duration) -> Result<File> {
        self.refuse_journal()?;
        let start = Instant::now();
        while self.is_open_here() {
            if start.elapsed() >= wait {
                let why = "this program has it open; it has to close it first";
                return Err(Error::Busy(format!("{}: {why}", self.0.display())));
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        let tables = File::options().read(true).write(true).open(self.0)?;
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
        self.is_any_here(|_| true)
    }

    /// Refuse a file this process keeps for itself. The engine's lock on it
    /// is one of the process, and shows on the descriptor that asked for it.
    pub(crate) fn refuse_kept_here(&self) -> Result<()> {
        let kept = self.is_any_here(|open| {
            fs::read_to_string(Path::new("/proc/self/fdinfo").join(open))
                .is_ok_and(|locks| locks.contains("POSIX"))
        });
        if kept {
            let why = "this program keeps it for itself; use Open::shared everywhere";
            return Err(Error::Busy(format!("{}: {why}", self.0.display())));
        }
        Ok(())
    }

    /// Whether a descriptor this process has on the file is one of `those`.
    fn is_any_here(&self, those: impl Fn(&OsStr) -> bool) -> bool {
        let Ok(this) = fs::metadata(self.0) else {
            return false;
        };
        fs::read_dir("/proc/self/fd").is_ok_and(|open| {
            open.flatten().any(|one| {
                fs::metadata(one.path())
                    .is_ok_and(|found| (found.dev(), found.ino()) == (this.dev(), this.ino()))
                    && those(&one.file_name())
            })
        })
    }

    /// A change SQLite was cut off in lies in a journal this engine does
    /// not read. A finished one is empty, or starts with zeros.
    pub(crate) fn refuse_journal(&self) -> Result<()> {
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
