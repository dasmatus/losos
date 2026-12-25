//! One name in one open folder. Whatever happens to the path above it, this
//! stays the same place.

use std::ffi::OsString;
use std::fs::File;
use std::io;
use std::os::fd::{AsRawFd as _, OwnedFd};
use std::os::unix::ffi::OsStrExt as _;

use losos_t3_core::{Kind, Stamp};
use rustix::fs::{
    chmodat, mkdirat, openat, readlinkat, statat, symlinkat, unlinkat, AtFlags, Dir, FileType,
    Mode, OFlags, Stat, CWD,
};
use rustix::io::Errno;

/// A name in a folder, never followed when it is a symlink.
pub(crate) struct Spot {
    folder: OwnedFd,
    name: OsString,
}

impl Spot {
    pub(crate) fn new(folder: OwnedFd, name: OsString) -> Self {
        Self { folder, name }
    }

    pub(crate) fn folder(&self) -> &OwnedFd {
        &self.folder
    }

    pub(crate) fn name(&self) -> &OsString {
        &self.name
    }

    /// What is there; sockets, pipes and devices count as nothing.
    pub(crate) fn stamp(&self) -> io::Result<Option<Stamp>> {
        let stat = match statat(&self.folder, &self.name, AtFlags::SYMLINK_NOFOLLOW) {
            Ok(stat) => stat,
            Err(Errno::NOENT) => return Ok(None),
            Err(error) => return Err(error.into()),
        };
        if FileType::from_raw_mode(stat.st_mode) != FileType::Symlink {
            return Ok(Self::stamp_of(&stat));
        }
        match readlinkat(&self.folder, &self.name, Vec::new()) {
            Ok(target) => {
                let target = target.into_bytes();
                Ok(Some(Stamp::new(0, Kind::Link { target })))
            }
            // It became something else just now, and that will be told.
            Err(Errno::NOENT | Errno::INVAL) => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    pub(crate) fn stamp_of(stat: &Stat) -> Option<Stamp> {
        let kind = match FileType::from_raw_mode(stat.st_mode) {
            FileType::Directory => Kind::Folder,
            FileType::RegularFile => Kind::File {
                size: u64::try_from(stat.st_size).unwrap_or(0),
                changed: Self::nanoseconds(stat),
            },
            _ => return None,
        };
        Some(Stamp::new(stat.st_mode, kind))
    }

    fn nanoseconds(stat: &Stat) -> i64 {
        let part = i64::try_from(stat.st_mtime_nsec).unwrap_or(0);
        stat.st_mtime
            .saturating_mul(1_000_000_000)
            .saturating_add(part)
    }

    /// Open the file for reading. A pipe put in its place does not block.
    pub(crate) fn read(&self) -> io::Result<File> {
        let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
        Ok(openat(&self.folder, &self.name, flags, Mode::empty())?.into())
    }

    /// The names in this folder.
    pub(crate) fn list(&self) -> io::Result<Vec<Vec<u8>>> {
        let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::DIRECTORY | OFlags::CLOEXEC;
        Self::names(&openat(&self.folder, &self.name, flags, Mode::empty())?)
    }

    pub(crate) fn names(folder: &OwnedFd) -> io::Result<Vec<Vec<u8>>> {
        let mut names = Vec::new();
        for entry in Dir::read_from(folder)? {
            let name = entry?.file_name().to_bytes().to_vec();
            if !matches!(name.as_slice(), b"." | b"..") {
                names.push(name);
            }
        }
        Ok(names)
    }

    /// This name as a folder of its own.
    pub(crate) fn open(&self) -> io::Result<OwnedFd> {
        let flags = OFlags::PATH | OFlags::NOFOLLOW | OFlags::DIRECTORY | OFlags::CLOEXEC;
        Ok(openat(&self.folder, &self.name, flags, Mode::empty())?)
    }

    pub(crate) fn make_folder(&self, mode: u32) -> io::Result<()> {
        self.with_leave(
            || match mkdirat(&self.folder, &self.name, Mode::from(mode)) {
                Err(Errno::EXIST) => Ok(()),
                done => done,
            },
        )?;
        // The mode without the umask, by the open folder: another session
        // may put a symlink in its place, and chmod follows those.
        let open = self.open()?;
        let folder = format!("/proc/self/fd/{}", open.as_raw_fd());
        Ok(chmodat(CWD, folder, Mode::from(mode), AtFlags::empty())?)
    }

    pub(crate) fn make_link(&self, target: &[u8]) -> io::Result<()> {
        let target = std::ffi::OsStr::from_bytes(target);
        self.with_leave(|| symlinkat(target, &self.folder, &self.name))
    }

    /// Remove the file or the symlink.
    pub(crate) fn remove(&self) -> io::Result<()> {
        self.with_leave(
            || match unlinkat(&self.folder, &self.name, AtFlags::empty()) {
                Err(Errno::NOENT) => Ok(()),
                done => done,
            },
        )
    }

    /// Remove the folder and everything in it.
    pub(crate) fn remove_folder(&self) -> io::Result<()> {
        let inside = self.open()?;
        for name in self.list()? {
            let name = std::ffi::OsStr::from_bytes(&name).to_owned();
            let spot = Self::new(inside.try_clone()?, name);
            match statat(&spot.folder, &spot.name, AtFlags::SYMLINK_NOFOLLOW) {
                Ok(stat) if FileType::from_raw_mode(stat.st_mode) == FileType::Directory => {
                    spot.remove_folder()?;
                }
                _ => spot.remove()?,
            }
        }
        self.with_leave(|| unlinkat(&self.folder, &self.name, AtFlags::REMOVEDIR))
    }

    /// Do `work` in the folder, which may be one its owner cannot write to:
    /// a read-only folder is made with what is in it.
    pub(crate) fn with_leave(&self, work: impl Fn() -> rustix::io::Result<()>) -> io::Result<()> {
        match work() {
            Err(Errno::ACCESS) => {}
            done => return Ok(done?),
        }
        let mode = Mode::from_raw_mode(rustix::fs::fstat(&self.folder)?.st_mode);
        chmodat(&self.folder, ".", mode | Mode::RWXU, AtFlags::empty())?;
        let done = work();
        chmodat(&self.folder, ".", mode, AtFlags::empty())?;
        Ok(done?)
    }
}
