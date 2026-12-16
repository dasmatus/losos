//! Whole trees beneath a job's folder: an artifact packed from it and an
//! archive unpacked into it. Each folder is held open while its entries
//! are read or made, so a link the job plants meanwhile is never followed.

use super::Beneath;
use rustix::fs::{AtFlags, FileType, Mode, OFlags};
use std::ffi::OsStr;
use std::fs::File;
use std::io::{self, Read};
use std::os::fd::{AsFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::path::{Component, Path, PathBuf};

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
pub struct Packing<'a, W: io::Write> {
    pub tar: &'a mut tar::Builder<W>,
    pub budget: u64,
}

impl Beneath {
    /// Open the folder `path`, the root itself included, as a descriptor.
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
    pub fn kind(&self, path: &Path) -> Option<Kind> {
        let (parent, name) = (path.parent()?, path.file_name()?);
        let at = self.folder(parent).ok()?;
        let st = rustix::fs::statat(at, name, AtFlags::SYMLINK_NOFOLLOW).ok()?;
        Some(Kind::of(st.st_mode))
    }

    /// The names in the folder `path`, without `.` and `..`.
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

    /// Unpack a gzipped tarball into the folder `dir`, made beforehand.
    /// Files, folders and links only; nothing outside `dir` is touched.
    pub fn unpack(&self, archive: &[u8], dir: &Path, strip_first: bool) -> anyhow::Result<()> {
        // MultiGz: the run's artifacts ride as a second gzip member.
        let mut tar = tar::Archive::new(flate2::read::MultiGzDecoder::new(archive));
        tar.set_ignore_zeros(true);
        for entry in tar.entries()? {
            let mut entry = entry?;
            let path = entry.path()?.into_owned();
            let rel: PathBuf = path.components().skip(usize::from(strip_first)).collect();
            if rel.as_os_str().is_empty() {
                continue;
            }
            if !rel.components().all(|c| matches!(c, Component::Normal(_))) {
                anyhow::bail!(
                    "the archive names a path outside its directory: {}",
                    path.display()
                );
            }
            self.unpack_entry(&mut entry, &dir.join(&rel))?;
        }
        Ok(())
    }

    fn unpack_entry<R: Read>(&self, entry: &mut tar::Entry<R>, to: &Path) -> anyhow::Result<()> {
        let mode = entry.header().mode()? & 0o777;
        match entry.header().entry_type() {
            tar::EntryType::Directory => self.create_dir_all(to)?,
            tar::EntryType::Regular | tar::EntryType::Continuous => {
                if let Some(parent) = to.parent() {
                    self.create_dir_all(parent)?;
                }
                let mut bytes = Vec::new();
                entry.read_to_end(&mut bytes)?;
                self.write(to, &bytes)?;
                self.set_mode(to, mode)?;
            }
            tar::EntryType::Symlink => {
                let target = entry.link_name()?.unwrap_or_default().into_owned();
                let (Some(parent), Some(name)) = (to.parent(), to.file_name()) else {
                    return Ok(());
                };
                self.create_dir_all(parent)?;
                let at = self.folder(parent)?;
                rustix::fs::symlinkat(target.as_path(), at.as_fd(), name)?;
            }
            // Hard links, devices and the rest have no place in a job folder.
            _ => {}
        }
        Ok(())
    }
}
