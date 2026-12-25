//! The session's folders, held open. Every path is looked up from there
//! without ever following a symlink, so none can lead out of them.

use std::ffi::OsStr;
use std::fs::File;
use std::io;
use std::os::fd::OwnedFd;
use std::os::unix::ffi::OsStrExt as _;
use std::path::Path;

use losos_t3_core::{FilePath, Located, Root, Sort};
use rustix::fs::{mkdirat, openat, Mode, OFlags};
use rustix::io::{retry_on_intr, Errno};

use super::spot::Spot;

/// The home folder and the folders of the session.
pub(crate) struct Place {
    home: OwnedFd,
    folders: Vec<OwnedFd>,
}

impl Place {
    /// # Errors
    /// There is no home folder.
    pub(crate) fn open(home: &Path) -> io::Result<Self> {
        Ok(Self {
            home: File::open(home)?.into(),
            folders: Vec::new(),
        })
    }

    /// Open one more folder of the session, making it if it is not there.
    ///
    /// # Errors
    /// Something else is in its place, a symlink among them.
    pub(crate) fn add(&mut self, home: &FilePath, root: &Root) -> io::Result<()> {
        let inside = home
            .within(root.path())
            .ok_or(io::ErrorKind::InvalidInput)?;
        let folder = match root.sort() {
            Sort::File => Self::parent(inside),
            Sort::Project | Sort::Git | Sort::Agent => inside,
        };
        self.folders.push(Self::make(&self.home, folder)?);
        Ok(())
    }

    /// A folder below home, made if needed.
    pub(crate) fn make_own(&self, inside: &str) -> io::Result<OwnedFd> {
        Self::make(&self.home, inside.as_bytes())
    }

    /// Where `path` is, or nothing when no folder is there to hold it.
    pub(crate) fn spot(&self, path: &Located) -> io::Result<Option<Spot>> {
        let folder = Self::parent(path.inside());
        match Self::below(self.folder(path)?, folder) {
            Ok(folder) => Ok(Some(Self::named(folder, path))),
            Err(Errno::NOENT | Errno::NOTDIR | Errno::LOOP) => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    /// The same, making the folders above it. Nothing when a file or a
    /// symlink stands in the way.
    pub(crate) fn make_spot(&self, path: &Located) -> io::Result<Option<Spot>> {
        match Self::make(self.folder(path)?, Self::parent(path.inside())) {
            Ok(folder) => Ok(Some(Self::named(folder, path))),
            Err(error) if Self::is_in_the_way(&error) => Ok(None),
            Err(error) => Err(error),
        }
    }

    fn is_in_the_way(error: &io::Error) -> bool {
        [Errno::NOTDIR, Errno::LOOP]
            .iter()
            .any(|kind| error.raw_os_error() == Some(kind.raw_os_error()))
    }

    /// The names in the session's folder with this number.
    pub(crate) fn list(&self, number: usize) -> io::Result<Vec<Vec<u8>>> {
        let folder = self.folders.get(number).ok_or(io::ErrorKind::NotFound)?;
        let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC;
        Spot::names(&openat(folder, ".", flags, Mode::empty())?)
    }

    fn folder(&self, path: &Located) -> io::Result<&OwnedFd> {
        self.folders
            .get(path.root())
            .ok_or_else(|| io::ErrorKind::NotFound.into())
    }

    fn named(folder: OwnedFd, path: &Located) -> Spot {
        let name = path.inside().rsplit(|byte| *byte == b'/').next();
        Spot::new(folder, OsStr::from_bytes(name.unwrap_or_default()).into())
    }

    fn parent(inside: &[u8]) -> &[u8] {
        let end = inside.iter().rposition(|byte| *byte == b'/');
        &inside[..end.unwrap_or(0)]
    }

    /// One folder after the other, none of them a symlink. A path here has no
    /// `..` (`FilePath`), so it stays inside. `openat2` would do it at once,
    /// but the sandbox on the edge refuses that call (`RestrictSUIDSGID`).
    fn below(folder: &OwnedFd, inside: &[u8]) -> rustix::io::Result<OwnedFd> {
        let flags = OFlags::PATH | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        let enter =
            |at: &OwnedFd, part: &[u8]| retry_on_intr(|| openat(at, part, flags, Mode::empty()));
        inside
            .split(|byte| *byte == b'/')
            .filter(|part| !part.is_empty())
            .try_fold(enter(folder, b".")?, |at, part| enter(&at, part))
    }

    fn make(folder: &OwnedFd, inside: &[u8]) -> io::Result<OwnedFd> {
        match Self::below(folder, inside) {
            Err(Errno::NOENT) => {}
            done => return Ok(done?),
        }
        let mut at = Self::below(folder, b"")?;
        for part in inside.split(|byte| *byte == b'/') {
            match mkdirat(&at, part, Mode::from(0o755)) {
                Ok(()) | Err(Errno::EXIST) => {}
                Err(error) => return Err(error.into()),
            }
            at = Self::below(&at, part)?;
        }
        Ok(at)
    }
}
