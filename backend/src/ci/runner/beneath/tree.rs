//! Whole trees beneath a job's folder, packed into an artifact. Each folder
//! is held open while its entries are read, so a link the job plants
//! meanwhile is never followed.

use super::Beneath;
use rustix::fs::{AtFlags, FileType, Mode, OFlags};
use std::ffi::OsStr;
use std::fs::File;
use std::io::{self, Read};
use std::os::fd::OwnedFd;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

/// What a name in the folder is, looked at without following it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    File,
    Folder,
    Link,
    Other,
}

impl Kind {
    fn of(mode: u32) -> Kind {
        match FileType::from_raw_mode(mode) {
            FileType::RegularFile => Kind::File,
            FileType::Directory => Kind::Folder,
            FileType::Symlink => Kind::Link,
            _ => Kind::Other,
        }
    }
}

/// A tarball being written, and how many bytes it may still read in.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub struct Packing<'a, W: io::Write> {
    tar: &'a mut tar::Builder<W>,
    budget: u64,
}

impl Beneath {
    /// Open the folder `path`, the root itself included, as a descriptor.
    /// # Errors
    /// When reading or writing the files fails.
    pub fn folder(&self, path: &Path) -> io::Result<OwnedFd> {
        if path == self.root {
            return self.root();
        }
        let flags = OFlags::DIRECTORY | OFlags::RDONLY | OFlags::CLOEXEC;
        let rel = self.inside(path)?;
        Ok(rustix::fs::openat2(
            self.root()?,
            rel,
            flags,
            Mode::empty(),
            Self::resolve(),
        )?)
    }

    /// What `path` is; `None` when there is nothing there.
    #[must_use]
    pub fn kind(&self, path: &Path) -> Option<Kind> {
        let (parent, name) = (path.parent()?, path.file_name()?);
        let at = self.folder(parent).ok()?;
        let st = rustix::fs::statat(at, name, AtFlags::SYMLINK_NOFOLLOW).ok()?;
        Some(Kind::of(st.st_mode))
    }

    /// The names in the folder `path`, without `.` and `..`.
    /// # Errors
    /// When reading or writing the files fails.
    pub fn names(&self, path: &Path) -> io::Result<Vec<PathBuf>> {
        Self::listing(&self.folder(path)?)
    }

    fn listing(at: &OwnedFd) -> io::Result<Vec<PathBuf>> {
        let mut names = Vec::new();
        for entry in rustix::fs::Dir::read_from(at)? {
            let bytes = entry?.file_name().to_bytes().to_vec();
            if bytes != b"." && bytes != b".." {
                names.push(PathBuf::from(OsStr::from_bytes(&bytes)));
            }
        }
        names.sort();
        Ok(names)
    }

    /// Add `path` (a file, a link or a whole folder) to `pack` as `name`.
    /// # Errors
    /// When reading or writing the files fails.
    pub fn pack<W: io::Write>(
        &self,
        pack: &mut Packing<W>,
        path: &Path,
        name: &Path,
    ) -> io::Result<()> {
        let (parent, file) = (path.parent(), path.file_name());
        let (Some(parent), Some(file)) = (parent, file) else {
            return Self::append_folder(pack, &self.folder(path)?, name);
        };
        Self::append(pack, &self.folder(parent)?, Path::new(file), name)
    }

    fn open_at(at: &OwnedFd, name: &Path, flags: OFlags) -> io::Result<OwnedFd> {
        let flags = flags | OFlags::CLOEXEC | OFlags::NOFOLLOW;
        Ok(rustix::fs::openat2(
            at,
            name,
            flags,
            Mode::empty(),
            Self::resolve(),
        )?)
    }

    fn append<W: io::Write>(
        pack: &mut Packing<W>,
        at: &OwnedFd,
        file: &Path,
        name: &Path,
    ) -> io::Result<()> {
        let st = rustix::fs::statat(at, file, AtFlags::SYMLINK_NOFOLLOW)?;
        let mut head = tar::Header::new_gnu();
        head.set_mode(st.st_mode & 0o7777);
        match Kind::of(st.st_mode) {
            Kind::File => {
                let mut bytes = Vec::new();
                let fd = Self::open_at(at, file, OFlags::RDONLY)?;
                File::from(fd)
                    .take(pack.budget + 1)
                    .read_to_end(&mut bytes)?;
                pack.budget = pack.budget.checked_sub(bytes.len() as u64).ok_or_else(|| {
                    io::Error::new(io::ErrorKind::FileTooLarge, "the artifact is too large")
                })?;
                head.set_entry_type(tar::EntryType::Regular);
                head.set_size(bytes.len() as u64);
                pack.tar.append_data(&mut head, name, bytes.as_slice())
            }
            Kind::Folder => {
                let fd = Self::open_at(at, file, OFlags::DIRECTORY | OFlags::RDONLY)?;
                Self::append_folder(pack, &fd, name)
            }
            Kind::Link => {
                let target = rustix::fs::readlinkat(at, file, Vec::new())?;
                head.set_entry_type(tar::EntryType::Symlink);
                head.set_size(0);
                let target = Path::new(OsStr::from_bytes(target.to_bytes()));
                pack.tar.append_link(&mut head, name, target)
            }
            Kind::Other => Ok(()),
        }
    }

    fn append_folder<W: io::Write>(
        pack: &mut Packing<W>,
        at: &OwnedFd,
        name: &Path,
    ) -> io::Result<()> {
        if !name.as_os_str().is_empty() {
            let mut head = tar::Header::new_gnu();
            head.set_entry_type(tar::EntryType::Directory);
            head.set_mode(0o755);
            head.set_size(0);
            pack.tar.append_data(&mut head, name, io::empty())?;
        }
        for file in Self::listing(at)? {
            Self::append(pack, at, &file, &name.join(&file))?;
        }
        Ok(())
    }
}
