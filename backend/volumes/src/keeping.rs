//! Making and deleting the copies on a box's shelf.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use crate::message::{Holder, Reply};
use crate::record::Record;
use crate::shelf::{Held, Shelf};
use crate::store::Store;

impl Shelf {
    /// Hold a new copy; asking again for the same volume is no error.
    pub(crate) fn create(&self, record: &Record) -> anyhow::Result<Reply> {
        anyhow::ensure!(record.valid(), "not a volume this box can hold");
        anyhow::ensure!(!self.was_deleted(&record.id), "the volume was deleted");
        if let Some(state) = self.state(&record.name)? {
            anyhow::ensure!(state.record == *record, "another volume has this name");
            return Ok(Reply::Done {
                version: state.version,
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
        let copy = Held { store, heard: None };
        self.held
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(record.name.clone(), Arc::new(Mutex::new(copy)));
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

    pub(crate) fn remove(&self, peer: &str, volume: &Holder) -> anyhow::Result<Reply> {
        anyhow::ensure!(Record::valid_id(&volume.id), "no volume has this id");
        let state = self.state(&volume.name)?;
        let Some(state) = state.filter(|state| state.record.id == volume.id) else {
            std::fs::write(self.mark(&volume.id), "")?;
            return Ok(Reply::Missing);
        };
        if let Some(writer) = state.writer.filter(|writer| writer != peer) {
            anyhow::bail!("{writer} has it mounted");
        }
        std::fs::write(self.mark(&volume.id), "")?;
        std::fs::File::open(&self.root)?.sync_all()?;
        self.held
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&volume.name);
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
