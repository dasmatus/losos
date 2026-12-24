//! Making and deleting the copies on a box's shelf.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use crate::message::{Holder, Reply};
use crate::record::Record;
use crate::shelf::{Held, Shelf};
use crate::store::Store;

impl Shelf {
    /// Hold a new copy; asking again for the same volume is no error. The
    /// shelf waits meanwhile, so of two volumes that want one name at once
    /// the second is refused and never takes the place of the first.
    pub(crate) fn create(&self, record: &Record) -> anyhow::Result<Reply> {
        anyhow::ensure!(record.valid(), "not a volume this box can hold");
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        anyhow::ensure!(!self.was_deleted(&record.id), "the volume was deleted");
        if let Some(copy) = self.held_in(&mut held, &record.name)? {
            let copy = copy.lock().unwrap_or_else(PoisonError::into_inner);
            let meta = copy.store.meta()?;
            if meta.record != *record {
                return Ok(Reply::Taken);
            }
            return Ok(Reply::Done {
                version: meta.version,
            });
        }
        anyhow::ensure!(record.bytes() <= self.free(), "not enough free space");
        let file = self.file(&record.name);
        let fresh = file.with_extension("new");
        Self::delete(&fresh)?;
        drop(Store::create(&fresh, record)?);
        std::fs::rename(&fresh, &file)?;
        std::fs::File::open(&self.root)?.sync_all()?;
        let store = Store::open(&file)?;
        let version = store.meta()?.version;
        let copy = Arc::new(Mutex::new(Held::new(store, None)));
        held.insert(record.name.clone(), copy);
        Ok(Reply::Done { version })
    }

    fn mark(&self, id: &str) -> PathBuf {
        self.root.join(format!("{id}.deleted"))
    }

    /// Whether this box was told to delete the volume `id`. The mark stays,
    /// so a copy on a box that was off then is known for a leftover.
    pub(crate) fn was_deleted(&self, id: &str) -> bool {
        Record::valid_id(id) && self.mark(id).exists()
    }

    /// Remember the delete, on disk before anyone is told it is done.
    fn note_deleted(&self, id: &str) -> anyhow::Result<()> {
        std::fs::write(self.mark(id), "")?;
        Ok(std::fs::File::open(&self.root)?.sync_all()?)
    }

    /// Delete the copy. Nobody can open it or be promised it meanwhile.
    pub(crate) fn remove(&self, peer: &str, volume: &Holder) -> anyhow::Result<Reply> {
        anyhow::ensure!(Record::valid_id(&volume.id), "no volume has this id");
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        let copy = self.held_in(&mut held, &volume.name)?;
        let mut copy = copy
            .as_ref()
            .map(|copy| copy.lock().unwrap_or_else(PoisonError::into_inner));
        let state = copy.as_ref().map(|copy| copy.state(self.lease));
        let state = state.transpose()?.flatten();
        let Some(state) = state.filter(|state| state.record.id == volume.id) else {
            self.note_deleted(&volume.id)?;
            return Ok(Reply::Missing);
        };
        if let Some(writer) = state.writer.filter(|writer| writer != peer) {
            anyhow::bail!("{writer} has it mounted");
        }
        self.note_deleted(&volume.id)?;
        if let Some(copy) = copy.as_mut() {
            copy.gone = true;
        }
        held.remove(&volume.name);
        Self::delete(&self.file(&volume.name))?;
        Ok(Reply::Done {
            version: state.version,
        })
    }

    /// Delete a copy's file with the two SQLite keeps beside it.
    fn delete(file: &Path) -> anyhow::Result<()> {
        for tail in ["", "-wal", "-shm"] {
            let mut path = file.as_os_str().to_owned();
            path.push(tail);
            match std::fs::remove_file(PathBuf::from(path)) {
                Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                    return Err(error.into())
                }
                _ => {}
            }
        }
        Ok(())
    }
}
