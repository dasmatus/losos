//! Keeping SQLite out of a file this engine shares between processes. The
//! engine takes no lock of its own on one, and SQLite, thinking it is
//! alone, would delete the log when it closes. SQLite read-locks the same
//! 510 bytes before it reads, so each connection here write-locks one of
//! them: they do not meet each other, and the locks go with the process.

use crate::beside::Beside;
use crate::{Error, Result};
use nix::errno::Errno;
use nix::fcntl::{fcntl, FcntlArg};
use nix::libc;
use std::fs::{self, File};
use std::io::{self, ErrorKind};
use std::path::Path;

/// One held byte, given up when dropped.
pub(crate) struct Guard {
    _held: File,
    /// Whether nobody else had the file open when this was taken.
    alone: bool,
}

/// Where SQLite's locks are (`SHARED_FIRST` and `SHARED_SIZE`).
enum Shared {
    First = 0x4000_0002,
    Size = 510,
}

impl Guard {
    /// Hold a byte of the file at `path`, made when missing. `None` for a
    /// reader that may not write to the file, and so cannot lock it.
    pub(crate) fn take(path: &Path, read_only: bool) -> Result<Option<Self>> {
        let opened = File::options()
            .read(true)
            .write(true)
            .create(!read_only)
            .truncate(false)
            .open(path);
        let held = match opened {
            Err(why) if read_only && Self::is_refused(&why) => return Ok(None),
            opened => opened?,
        };
        let (first, size) = (Shared::First as i64, Shared::Size as i64);
        if Self::lock(&held, first, size)? {
            Self::ask(&held, libc::F_UNLCK, first + 1, size - 1).map_err(io::Error::from)?;
            return Ok(Some(Self {
                _held: held,
                alone: true,
            }));
        }
        for place in 0..size {
            if Self::lock(&held, first + place, 1)? {
                return Ok(Some(Self {
                    _held: held,
                    alone: false,
                }));
            }
        }
        let why = "another program has it open with SQLite";
        Err(Error::Busy(format!("{}: {why}", path.display())))
    }

    /// Throw away the engine's note about the log (`-tshm`) unless somebody
    /// uses it. The next to open reads the log itself: SQLite may have
    /// written a new one since, and by the note those rows would be lost.
    /// Says whether nobody did.
    pub(crate) fn forget_the_log(&self, path: &Path) -> Result<bool> {
        if !self.alone {
            return Ok(false);
        }
        match fs::remove_file(Beside::of(path).named("-tshm")) {
            Err(why) if why.kind() != ErrorKind::NotFound => Err(why.into()),
            _ => Ok(true),
        }
    }

    fn is_refused(why: &io::Error) -> bool {
        matches!(
            why.kind(),
            ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem
        )
    }

    /// The system's numbers are wider than the fields they go in.
    fn short(number: i32) -> std::result::Result<i16, Errno> {
        i16::try_from(number).map_err(|_| Errno::EOVERFLOW)
    }

    /// Whether the bytes from `place` on were free, and are now held.
    fn lock(file: &File, place: i64, size: i64) -> Result<bool> {
        match Self::ask(file, libc::F_WRLCK, place, size) {
            Ok(()) => Ok(true),
            Err(Errno::EACCES | Errno::EAGAIN) => Ok(false),
            Err(other) => Err(io::Error::from(other).into()),
        }
    }

    fn ask(file: &File, kind: i32, place: i64, size: i64) -> std::result::Result<(), Errno> {
        let bytes = libc::flock {
            l_type: Self::short(kind)?,
            l_whence: Self::short(libc::SEEK_SET)?,
            l_start: place,
            l_len: size,
            l_pid: 0,
        };
        fcntl(file, FcntlArg::F_OFD_SETLK(&bytes)).map(drop)
    }
}
