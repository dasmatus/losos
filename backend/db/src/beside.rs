//! The files that lie beside a file of tables: its write-ahead log, the
//! engine's note for sharing it, and what carrying it over leaves.

use crate::Result;
use std::fs::{self, File};
use std::os::unix::fs::{chown, MetadataExt};
use std::path::{Path, PathBuf};

/// A file of tables, for the names beside it.
pub(crate) struct Beside<'path>(&'path Path);

impl<'path> Beside<'path> {
    pub(crate) fn of(path: &'path Path) -> Self {
        Self(path)
    }

    /// The file's name with `ending` after it.
    pub(crate) fn named(&self, ending: &str) -> PathBuf {
        let mut name = self.0.as_os_str().to_owned();
        name.push(ending);
        PathBuf::from(name)
    }

    /// The folder the file is in, opened: to lock it, or to sync its names.
    pub(crate) fn folder(&self) -> Result<File> {
        let folder = self.0.parent();
        let folder = folder.filter(|name| !name.as_os_str().is_empty());
        Ok(File::open(folder.unwrap_or(Path::new(".")))?)
    }

    /// Hand what this process made beside the file to the file's owner, so
    /// a root program that looks in does not lock the service out.
    pub(crate) fn give_back(&self) -> Result<()> {
        let owner = fs::metadata(self.0)?;
        let ours = [
            "-wal",
            "-tshm",
            ".turso",
            ".before-turso",
            ".before-turso-wal",
        ];
        for ending in ours {
            let side = self.named(ending);
            let Ok(found) = fs::metadata(&side) else {
                continue;
            };
            if (found.uid(), found.gid()) != (owner.uid(), owner.gid()) {
                chown(&side, Some(owner.uid()), Some(owner.gid()))?;
            }
        }
        Ok(())
    }
}
