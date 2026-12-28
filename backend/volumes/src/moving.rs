//! Moving copies an older build made into files the engine may write to: it
//! damages the ones that shrink by themselves (`auto_vacuum`). The rows go
//! into a new file, read back before it takes the name, and the old one stays
//! as `<id>.before-turso`. Meanwhile the shelf refuses to open the copy.

use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::PoisonError;

use anyhow::{ensure, Context as _};
use losos_db::Open;

use crate::block::Block;
use crate::shelf::Shelf;
use crate::store::{Meta, Store};

/// What became of the copies an older build made.
#[derive(Debug, Default)]
pub struct Moved {
    moved: Vec<String>,
    /// Those still to move, each with what stood in the way.
    left: Vec<(String, anyhow::Error)>,
}

impl Moved {
    #[must_use]
    pub fn moved(&self) -> &[String] {
        &self.moved
    }

    #[must_use]
    pub fn left(&self) -> &[(String, anyhow::Error)] {
        &self.left
    }
}

impl Shelf {
    /// Move every copy that needs it. One that cannot be moved stays, and
    /// its volume counts it as out of reach.
    ///
    /// # Errors
    /// The folder of the copies cannot be read.
    pub fn move_old(&self) -> anyhow::Result<Moved> {
        let mut told = Moved::default();
        for name in self.names()? {
            match self.move_one(&name) {
                Ok(false) => {}
                Ok(true) => told.moved.push(name),
                Err(error) => told.left.push((name, error)),
            }
        }
        Ok(told)
    }

    /// Whether the copy of `name` waits to be moved. While its file is
    /// replaced a note stands in for it, with the volume's id.
    pub(crate) fn is_old(&self, name: &str) -> anyhow::Result<bool> {
        let file = self.file(name);
        Ok(Self::note(&file).exists() || (file.exists() && Open::shrinks(&file)?))
    }

    fn note(file: &Path) -> PathBuf {
        file.with_extension("moving")
    }

    pub(crate) fn kept(&self, id: &str) -> PathBuf {
        self.root().join(format!("{id}.before-turso"))
    }

    /// Look into a copy that waits to be moved, wherever its file is.
    pub(crate) fn look_old(&self, name: &str) -> anyhow::Result<Store> {
        let file = self.file(name);
        if file.exists() {
            return Ok(Store::look(&file)?);
        }
        let id = std::fs::read_to_string(Self::note(&file))?;
        Ok(Store::look(&self.kept(&id))?)
    }

    /// Delete all there is of a copy that waits to be moved. The shelf is
    /// locked meanwhile.
    pub(crate) fn delete_old(&self, name: &str, id: &str) -> anyhow::Result<()> {
        let file = self.file(name);
        Self::delete(&file.with_extension("moved"))?;
        if file.exists() {
            Self::delete(&self.kept(id))?;
        }
        Self::delete(&Self::note(&file))?;
        Self::delete(&file)?;
        Self::delete(&self.kept(id))?;
        self.sync()
    }

    fn move_one(&self, name: &str) -> anyhow::Result<bool> {
        // Looking at a file that is in use would give up the lock on it.
        let held = self.held().lock().unwrap_or_else(PoisonError::into_inner);
        if held.contains_key(name) || !self.is_old(name)? {
            return Ok(false);
        }
        let file = self.file(name);
        let fresh = file.with_extension("moved");
        Self::delete(&fresh)?;
        let there = file.exists();
        if there && !Open::shrinks(&file)? {
            // Only the note was left to clear.
            Self::delete(&Self::note(&file))?;
            self.sync()?;
            return Ok(true);
        }
        let meta = self.look_old(name)?.meta()?;
        let kept = self.kept(meta.record().id());
        if there {
            self.keep(&file, &kept)?;
        }
        drop(held);
        let size = std::fs::metadata(&kept)?.len();
        ensure!(size < self.free(), "{size} more bytes must be free");
        if let Err(error) = Self::fill(&Store::look(&kept)?, &meta, &fresh) {
            Self::delete(&fresh)?;
            return Err(error);
        }
        // Nobody may ask for the copy while neither file has its name.
        let _held = self.held().lock().unwrap_or_else(PoisonError::into_inner);
        if !self.is_old(name)? {
            // The volume was deleted meanwhile.
            Self::delete(&fresh)?;
            return Ok(false);
        }
        self.swap(&file, &fresh, meta.record().id())?;
        Ok(true)
    }

    /// Put the new file in the old one's place, step by step: a power cut
    /// after any of them leaves the note or the old file.
    fn swap(&self, file: &Path, fresh: &Path, id: &str) -> anyhow::Result<()> {
        let note = Self::note(file);
        std::fs::write(&note, id)?;
        File::open(&note)?.sync_all()?;
        self.sync()?;
        // The old log must be gone before the new file has the name, and the
        // old file before its log.
        if file.exists() {
            std::fs::remove_file(file)?;
            self.sync()?;
        }
        Self::delete(file)?;
        self.sync()?;
        std::fs::rename(fresh, file)?;
        // Reading it back left an empty log under its first name.
        Self::delete(fresh)?;
        self.sync()?;
        Self::delete(&note)?;
        self.sync()
    }

    /// Give the old file and its log a second name, the log first: once the
    /// file has it, all of the copy is there. Names an earlier try gave are
    /// given anew: an older build may have written to the copy since.
    fn keep(&self, old: &Path, kept: &Path) -> anyhow::Result<()> {
        Self::delete(kept)?;
        let (log, its) = (Self::beside(old, "-wal"), Self::beside(kept, "-wal"));
        if log.exists() {
            std::fs::hard_link(&log, &its)?;
        }
        std::fs::hard_link(old, kept)?;
        self.sync()
    }

    /// Write every block of `old` to a new copy at `to`, and read it back.
    fn fill(old: &Store, meta: &Meta, to: &Path) -> anyhow::Result<()> {
        let mut new = Store::create(to, meta.record())?;
        let mut after = None;
        loop {
            let blocks = old.next(after)?;
            let Some(last) = blocks.last() else {
                break;
            };
            after = Some(last.index());
            new.commit(meta.version(), &blocks)?;
        }
        new.commit(meta.version(), &[])?;
        new.promise(meta.epoch(), meta.writer())?;
        new.settle()?;
        let new = Store::look(to)?;
        ensure!(new.meta()? == *meta, "the new file tells another version");
        let mut after = None;
        loop {
            let (was, is): (Vec<Block>, _) = (old.next(after)?, new.next(after)?);
            ensure!(was == is, "a block after {after:?} reads back changed");
            let Some(last) = was.last() else {
                return Ok(());
            };
            after = Some(last.index());
        }
    }

    pub(crate) fn sync(&self) -> anyhow::Result<()> {
        File::open(self.root())?.sync_all().context("syncing names")
    }
}
