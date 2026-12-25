//! The old file as SQLite left it, kept beside the one that is taken over:
//! the tables and their log are one set, and a set once whole stays.

use crate::beside::Beside;
use crate::Result;
use std::fs::{self, File};
use std::io::{self, ErrorKind, Read as _, Seek as _};
use std::os::unix::fs::{chown, MetadataExt as _, OpenOptionsExt as _};
use std::path::{Path, PathBuf};

/// One set. Its tables get their name last, so they say it is whole.
pub(crate) struct Kept(PathBuf);

impl Kept {
    /// Keep the file at `path`. An earlier set is never added to: the next
    /// one gets a number, unless the newest holds the same bytes already.
    /// The caller holds `tables`, the file itself: opening it here again
    /// would give up the lock on it when that is closed.
    pub(crate) fn keep(tables: &File, path: &Path) -> Result<()> {
        let mut number = 1;
        while Self::numbered(path, number).0.exists() {
            number += 1;
        }
        if number > 1 && Self::numbered(path, number - 1).holds(tables, path)? {
            return Ok(());
        }
        Self::numbered(path, number).fill(tables, path)
    }

    fn numbered(path: &Path, number: u32) -> Self {
        Self(Beside::of(path).named(&match number {
            1 => ".before-turso".to_owned(),
            later => format!(".before-turso.{later}"),
        }))
    }

    /// Whether the set is `path` and its log, byte for byte.
    fn holds(&self, tables: &File, path: &Path) -> Result<bool> {
        if !Self::same(&File::open(&self.0)?, tables)? {
            return Ok(false);
        }
        let (kept, now) = (
            Beside::of(&self.0).named("-wal"),
            Beside::of(path).named("-wal"),
        );
        let size = |path: &Path| fs::metadata(path).map_or(0, |found| found.len());
        // A missing log is an empty one.
        if size(&kept) == 0 || size(&now) == 0 {
            return Ok(size(&kept) == size(&now));
        }
        Self::same(&File::open(kept)?, &File::open(now)?)
    }

    /// Whether two files hold the same bytes.
    fn same(mut kept: &File, mut now: &File) -> Result<bool> {
        if kept.metadata()?.len() != now.metadata()?.len() {
            return Ok(false);
        }
        now.rewind()?;
        let (mut left, mut right) = (vec![0; 1 << 20], vec![0; 1 << 20]);
        loop {
            let read = now.read(&mut right)?;
            if read == 0 {
                return Ok(true);
            }
            kept.read_exact(&mut left[..read])?;
            if left[..read] != right[..read] {
                return Ok(false);
            }
        }
    }

    /// The log first. One that a cut left without its tables is replaced.
    fn fill(&self, tables: &File, path: &Path) -> Result<()> {
        let to = Beside::of(&self.0).named("-wal");
        match File::open(Beside::of(path).named("-wal")) {
            Err(why) if why.kind() == ErrorKind::NotFound => Self::remove(&to)?,
            log => Self::copy(&log?, &to)?,
        }
        Self::copy(tables, &self.0)?;
        Ok(Beside::of(path).folder()?.sync_all()?)
    }

    /// Copy one file. It takes its name only once it is whole, and a full
    /// disk gets back what a failed copy took.
    fn copy(from: &File, to: &Path) -> Result<()> {
        let part = Beside::of(to).named(".part");
        let copied = Self::write(from, &part);
        if copied.is_err() {
            Self::remove(&part)?;
        }
        copied?;
        Ok(fs::rename(&part, to)?)
    }

    fn write(mut from: &File, part: &Path) -> Result<()> {
        let owner = from.metadata()?;
        let mut new = File::options();
        let mut new = new
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(part)?;
        from.rewind()?;
        io::copy(&mut from, &mut new)?;
        new.set_permissions(owner.permissions())?;
        let made = new.metadata()?;
        if (owner.uid(), owner.gid()) != (made.uid(), made.gid()) {
            chown(part, Some(owner.uid()), Some(owner.gid()))?;
        }
        Ok(new.sync_all()?)
    }

    fn remove(path: &Path) -> Result<()> {
        match fs::remove_file(path) {
            Err(why) if why.kind() != ErrorKind::NotFound => Err(why.into()),
            _ => Ok(()),
        }
    }
}
