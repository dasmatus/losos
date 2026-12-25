//! Making and deleting the copies on a box's shelf.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use crate::block::Version;
use crate::message::{Holder, Reply};
use crate::record::Record;
use crate::shelf::{Copies, Held, Shelf};
use crate::store::Store;

impl Shelf {
    /// How long a writer may be silent before another box takes over.
    #[must_use]
    pub fn usual_lease() -> Duration {
        Duration::from_secs(30)
    }

    /// Hold a new copy; asking again for the same volume is no error. The
    /// shelf waits meanwhile, so of two volumes that want one name at once
    /// the second is refused and never takes the place of the first.
    pub(crate) fn create(&self, record: &Record) -> anyhow::Result<Reply> {
        anyhow::ensure!(record.valid(), "not a volume this box can hold");
        let mut held = self.held().lock().unwrap_or_else(PoisonError::into_inner);
        anyhow::ensure!(!self.was_deleted(record.id()), "the volume was deleted");
        if let Some(copy) = self.held_in(&mut held, record.name())? {
            let mut copy = copy.lock().unwrap_or_else(PoisonError::into_inner);
            copy.store_mut().be_whole()?;
            let meta = copy.store().meta()?;
            if *meta.record() != *record {
                return Ok(Reply::Taken);
            }
            return Ok(Reply::Done {
                version: meta.version(),
            });
        }
        // One id is one volume: deleting the second would tell of the first.
        let twice = self.is_held(&mut held, record.name(), record.id());
        anyhow::ensure!(!twice.unwrap_or(false), "a volume here has this id");
        anyhow::ensure!(record.bytes() <= self.free(), "not enough free space");
        let file = self.file(record.name());
        let fresh = file.with_extension("new");
        Self::delete(&fresh)?;
        Store::create(&fresh, record)?.settle()?;
        // The engine would replay the log a half-done delete left here.
        Self::delete(&file)?;
        std::fs::rename(&fresh, &file)?;
        self.sync()?;
        let store = Store::open(&file)?;
        self.sync()?;
        let version = store.meta()?.version();
        let copy = Arc::new(Mutex::new(Held::new(store, None)));
        held.insert(record.name().clone(), (record.id().clone(), copy));
        Ok(Reply::Done { version })
    }

    fn mark(&self, id: &str) -> PathBuf {
        self.root().join(format!("{id}.deleted"))
    }

    /// Whether this box was told to delete the volume `id`. The mark stays,
    /// so a copy on a box that was off then is known for a leftover.
    pub(crate) fn was_deleted(&self, id: &str) -> bool {
        Record::valid_id(id) && self.mark(id).exists()
    }

    /// Remember the delete, on disk before anyone is told it is done.
    fn note_deleted(&self, id: &str) -> anyhow::Result<()> {
        std::fs::write(self.mark(id), "")?;
        self.sync()
    }

    /// Whether a copy of the volume `id` is here under another name. A note
    /// that it was deleted would then count against a volume in use.
    fn is_held(&self, held: &mut Copies, name: &str, id: &str) -> anyhow::Result<bool> {
        let mut unread = None;
        for other in self.names()? {
            if other == name {
                continue;
            }
            unread = self.held_in(held, &other).err().or(unread);
            if held.get(&other).is_some_and(|(its, _)| its == id) {
                return Ok(true);
            }
        }
        unread.map_or(Ok(false), Err)
    }

    /// Delete the copy. Nobody can open it or be promised it meanwhile, and
    /// one that is mounted stays, also when its own box asks: that box may
    /// have been told by others that the volume is gone.
    pub(crate) fn remove(&self, volume: &Holder) -> anyhow::Result<Reply> {
        anyhow::ensure!(Record::valid_id(volume.id()), "no volume has this id");
        let mut held = self.held().lock().unwrap_or_else(PoisonError::into_inner);
        if Record::valid_name(volume.name()) && self.is_old(volume.name())? {
            return self.remove_old(volume);
        }
        let copy = self.held_in(&mut held, volume.name())?;
        let elsewhere = self.is_held(&mut held, volume.name(), volume.id());
        let twice = *elsewhere.as_ref().unwrap_or(&false);
        anyhow::ensure!(!twice, "that volume has another name here");
        let mut copy = copy
            .as_ref()
            .map(|copy| copy.lock().unwrap_or_else(PoisonError::into_inner));
        let there = copy.as_ref().filter(|copy| !copy.gone());
        let owner = there.map(|copy| copy.owner(self.lease())).transpose()?;
        let Some((_, writer)) = owner.filter(|(record, _)| *record.id() == *volume.id()) else {
            // A copy that cannot be read may be the one.
            elsewhere?;
            self.note_deleted(volume.id())?;
            Self::delete(&self.kept(volume.id()))?;
            return Ok(Reply::Missing);
        };
        if let Some(writer) = writer {
            anyhow::bail!("{writer} has it mounted");
        }
        self.note_deleted(volume.id())?;
        if let Some(copy) = copy.as_mut() {
            copy.set_gone(true);
        }
        held.remove(volume.name());
        // First: with the copy gone nobody would ask for this again.
        Self::delete(&self.kept(volume.id()))?;
        Self::delete(&self.file(volume.name()))?;
        Ok(Reply::Done {
            version: Version::default(),
        })
    }

    /// Delete a copy that waits to be moved, for want of space perhaps. Its
    /// last writer counts as heard when this shelf began, as with others.
    fn remove_old(&self, volume: &Holder) -> anyhow::Result<Reply> {
        let (record, writer) = self.look_old(volume.name())?.owner()?;
        anyhow::ensure!(
            *record.id() == *volume.id(),
            "another volume waits to be moved"
        );
        let leased = !writer.is_empty() && self.up_for() < self.lease();
        anyhow::ensure!(!leased, "{writer} may have it mounted");
        self.note_deleted(volume.id())?;
        self.delete_old(volume.name(), volume.id())?;
        Ok(Reply::Done {
            version: Version::default(),
        })
    }

    /// Delete a copy's file with those the engines keep beside it.
    pub(crate) fn delete(file: &Path) -> anyhow::Result<()> {
        for tail in ["", "-wal", "-shm", "-tshm"] {
            match std::fs::remove_file(Self::beside(file, tail)) {
                Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                    return Err(error.into())
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// The name of a file the engine keeps beside `file`.
    pub(crate) fn beside(file: &Path, tail: &str) -> PathBuf {
        let mut path = file.as_os_str().to_owned();
        path.push(tail);
        path.into()
    }
}
