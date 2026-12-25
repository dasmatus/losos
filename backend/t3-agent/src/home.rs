//! The home folder that holds all the session's folders.

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt as _;
use std::path::{Path, PathBuf};

use losos_t3_core::FilePath;

/// Its name is the same on the edge and in the machine, since agents write
/// whole paths into their transcripts. It may lie elsewhere for now: the
/// tests keep both homes on one computer.
#[derive(Debug, Clone)]
pub(crate) struct Home {
    name: FilePath,
    at: PathBuf,
}

impl Home {
    pub(crate) fn new(name: FilePath) -> Self {
        let at = OsStr::from_bytes(name.bytes()).into();
        Self { name, at }
    }

    pub(crate) fn lying_at(self, at: PathBuf) -> Self {
        Self { at, ..self }
    }

    pub(crate) fn name(&self) -> &FilePath {
        &self.name
    }

    pub(crate) fn at(&self) -> &Path {
        &self.at
    }

    /// Where a path of the session lies on this machine.
    pub(crate) fn place(&self, path: &FilePath) -> PathBuf {
        match self.name.within(path) {
            Some(inside) => self.at.join(OsStr::from_bytes(inside)),
            None => OsStr::from_bytes(path.bytes()).into(),
        }
    }
}
