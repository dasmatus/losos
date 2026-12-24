//! Keeping SQLite out of a file this engine shares between processes. The
//! engine takes no lock of its own on one, and SQLite, thinking it is
//! alone, would delete the log when it closes. SQLite read-locks the same
//! 510 bytes before it reads, so each connection here write-locks one of
//! them: they do not meet each other, and the locks go with the process.

use crate::{Error, Result};
use nix::errno::Errno;
use nix::fcntl::{fcntl, FcntlArg};
use nix::libc;
use std::fs::File;
use std::io::{self, ErrorKind};
use std::path::Path;

/// One held byte, given up when dropped.
pub(crate) struct Guard {
    _held: File,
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
        for place in 0..Shared::Size as i64 {
            if Self::lock(&held, Shared::First as i64 + place)? {
                return Ok(Some(Self { _held: held }));
            }
        }
        let why = "another program has it open with SQLite";
        Err(Error::Busy(format!("{}: {why}", path.display())))
    }

    fn is_refused(why: &io::Error) -> bool {
        matches!(
            why.kind(),
            ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem
        )
    }

    /// The system's numbers are wider than the fields they go in.
    fn short(number: i32) -> Result<i16> {
        Ok(i16::try_from(number).map_err(io::Error::other)?)
    }

    /// Whether the byte at `place` was free, and is now held.
    fn lock(file: &File, place: i64) -> Result<bool> {
        let byte = libc::flock {
            l_type: Self::short(libc::F_WRLCK)?,
            l_whence: Self::short(libc::SEEK_SET)?,
            l_start: place,
            l_len: 1,
            l_pid: 0,
        };
        match fcntl(file, FcntlArg::F_OFD_SETLK(&byte)) {
            Ok(_) => Ok(true),
            Err(Errno::EACCES | Errno::EAGAIN) => Ok(false),
            Err(other) => Err(io::Error::from(other).into()),
        }
    }
}
