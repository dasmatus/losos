//! The store in memory, for the tests of live editing.

use super::{CollabStore, FileId, FileInfo, Perm, WriteError};
use std::collections::HashMap;
use std::io;
use std::sync::{Mutex, PoisonError};

/// An in-memory store, for tests.
#[derive(Default)]
pub(crate) struct MemStore {
    inner: Mutex<MemInner>,
}

#[derive(Default)]
struct MemInner {
    files: HashMap<FileId, (FileInfo, Vec<u8>, Option<FileId>)>,
    grants: HashMap<(String, FileId), Perm>,
    next: FileId,
    writes: u64,
}

impl MemStore {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, MemInner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Add a file (or, with `None` content, a folder) and return its id.
    pub(crate) fn add(
        &self,
        owner: &str,
        parent: Option<FileId>,
        name: &str,
        content: Option<&[u8]>,
    ) -> FileId {
        let mut s = self.lock();
        s.next += 1;
        s.writes += 1;
        let id = s.next;
        let info = FileInfo::build()
            .id(id)
            .owner(owner.into())
            .name(name.into())
            .parent(parent)
            .folder(content.is_none())
            .size(content.map_or(0, |c| c.len() as u64))
            .etag(format!("e{}", s.writes))
            .done();
        s.files
            .insert(id, (info, content.unwrap_or_default().to_vec(), parent));
        s.grants.insert((owner.into(), id), Perm::Edit);
        id
    }

    /// Write as some other door would (a sync app), ignoring `ETags`.
    pub(crate) fn overwrite(&self, file: FileId, bytes: &[u8]) -> String {
        let mut s = self.lock();
        s.writes += 1;
        let etag = format!("e{}", s.writes);
        if let Some((info, content, _)) = s.files.get_mut(&file) {
            *content = bytes.to_vec();
            info.set_size(bytes.len() as u64);
            info.etag_mut().clone_from(&etag);
        }
        etag
    }

    /// Report another size than the bytes have, as a packed document's
    /// archive does: its pictures count, its text is what opens.
    pub(crate) fn report_size(&self, file: FileId, size: u64) {
        if let Some((info, _, _)) = self.lock().files.get_mut(&file) {
            info.set_size(size);
        }
    }

    /// The bytes as they stand, for assertions.
    pub(crate) fn content(&self, file: FileId) -> String {
        String::from_utf8_lossy(&self.lock().files[&file].1).into_owned()
    }
}

impl CollabStore for MemStore {
    fn stat(&self, file: FileId) -> io::Result<Option<FileInfo>> {
        Ok(self.lock().files.get(&file).map(|f| f.0.clone()))
    }

    fn access(&self, login: &str, file: FileId) -> Perm {
        let s = self.lock();
        // A grant on a folder covers what is inside it.
        let mut at = Some(file);
        while let Some(id) = at {
            if let Some(p) = s.grants.get(&(login.to_string(), id)) {
                return *p;
            }
            at = s.files.get(&id).and_then(|f| f.2);
        }
        Perm::None
    }

    fn read(&self, file: FileId) -> io::Result<Vec<u8>> {
        self.lock()
            .files
            .get(&file)
            .map(|f| f.1.clone())
            .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))
    }

    fn write(
        &self,
        file: FileId,
        bytes: &[u8],
        if_match: &str,
        _by: &str,
    ) -> Result<String, WriteError> {
        let mut s = self.lock();
        s.writes += 1;
        let etag = format!("e{}", s.writes);
        let entry = s
            .files
            .get_mut(&file)
            .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))?;
        if *entry.0.etag() != if_match {
            return Err(WriteError::Conflict(entry.0.etag().clone()));
        }
        entry.1 = bytes.to_vec();
        entry.0.set_size(bytes.len() as u64);
        entry.0.etag_mut().clone_from(&etag);
        Ok(etag)
    }

    fn list(&self, folder: FileId) -> io::Result<Vec<FileInfo>> {
        let s = self.lock();
        let mut out: Vec<FileInfo> = s
            .files
            .values()
            .filter(|f| f.2 == Some(folder))
            .map(|f| f.0.clone())
            .collect();
        out.sort_by(|a, b| a.name().cmp(b.name()));
        Ok(out)
    }
}
