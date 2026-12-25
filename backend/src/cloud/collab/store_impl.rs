//! Live editing over the cloud's own store: the files people see in the web
//! app, the sync apps and `WebDAV`. A write from the editor is an ordinary
//! commit with `If-Match`, so it keeps a version and reaches the sync apps
//! like any other.

use std::io::{self, Write};
use std::sync::{Arc, Weak};

use super::store::{CollabStore, FileId, FileInfo, Perm, WriteError};
use crate::cloud::store::{parent_of, Commit, Entry, StoreError};
use crate::cloud::Cloud;

/// The cloud's store, as live editing sees it. Weak, because the cloud
/// holds the mesh that holds this.
#[derive(losos_fields::Fields)]
#[fields(names(value), new)]
pub struct CloudStore(Weak<Cloud>);

fn io_err(e: StoreError) -> io::Error {
    match e {
        StoreError::NotFound => io::Error::from(io::ErrorKind::NotFound),
        StoreError::Io(e) => e,
        e => io::Error::other(e.to_string()),
    }
}

impl CloudStore {
    fn cloud(&self) -> io::Result<Arc<Cloud>> {
        self.0
            .upgrade()
            .ok_or_else(|| io::Error::other("the cloud is shutting down"))
    }

    fn info(e: &Entry, parent: Option<FileId>) -> FileInfo {
        FileInfo::build()
            .id(e.id())
            .owner(e.owner().clone())
            .name(e.name().clone())
            .parent(parent)
            .folder(e.dir())
            .size(e.size())
            .etag(e.etag().clone())
            .done()
    }
}

impl CollabStore for CloudStore {
    fn stat(&self, file: FileId) -> io::Result<Option<FileInfo>> {
        let cloud = self.cloud()?;
        let e = match cloud.store.by_id_any(file) {
            Ok(e) => e,
            Err(StoreError::NotFound) => return Ok(None),
            Err(e) => return Err(io_err(e)),
        };
        // The owner's root has no folder above it.
        let parent = match parent_of(e.path()) {
            Some(p) => Some(cloud.store.stat(e.owner(), p).map_err(io_err)?.id()),
            None => None,
        };
        Ok(Some(Self::info(&e, parent)))
    }

    fn access(&self, login: &str, file: FileId) -> Perm {
        let Ok(cloud) = self.cloud() else {
            return Perm::None;
        };
        let Ok(e) = cloud.store.by_id_any(file) else {
            return Perm::None;
        };
        if *e.owner() == login {
            return Perm::Edit;
        }
        if login.contains('@') {
            if let Some(mesh) = cloud.mesh.get() {
                return mesh.guest_access(login, file);
            }
        }
        Perm::None
    }

    fn read(&self, file: FileId) -> io::Result<Vec<u8>> {
        let cloud = self.cloud()?;
        let e = cloud.store.by_id_any(file).map_err(io_err)?;
        let raw = cloud
            .store
            .read_bytes(e.owner(), e.path())
            .map_err(io_err)?;
        // A packed LosOS Office document opens as its plain document; live
        // editing never sees the archive container.
        if crate::office::archive::is_packed(e.name()) {
            let package = crate::office::archive::unpack(&raw).map_err(io::Error::other)?;
            Ok(package.into_document().into_bytes())
        } else {
            Ok(raw)
        }
    }

    fn write(
        &self,
        file: FileId,
        bytes: &[u8],
        if_match: &str,
        _by: &str,
    ) -> Result<String, WriteError> {
        let cloud = self.cloud()?;
        let e = cloud.store.by_id_any(file).map_err(io_err)?;
        if e.dir() {
            return Err(io::Error::other("a folder").into());
        }
        // A packed LosOS Office document keeps its archive: only the document
        // member is swapped, media and manifest are preserved.
        let committed: Vec<u8>;
        let commit_bytes: &[u8] = if crate::office::archive::is_packed(e.name()) {
            let current = cloud
                .store
                .read_bytes(e.owner(), e.path())
                .map_err(io_err)?;
            let text = std::str::from_utf8(bytes)
                .map_err(|e| io::Error::other(format!("document is not UTF-8: {e}")))?;
            committed = crate::office::archive::replace_document(&current, text)
                .map_err(io::Error::other)?;
            &committed
        } else {
            bytes
        };
        let mut temp = cloud.store.temp_file(e.owner()).map_err(io_err)?;
        temp.write_all(commit_bytes)?;
        // The checksum is over what is actually committed.
        let sum = crate::cloud::util::sha1_hex(commit_bytes);
        match cloud.store.commit_file(
            e.owner(),
            e.path(),
            temp,
            Commit::default()
                .with_if_match(Some(if_match))
                .with_checksum(Some(format!("SHA1:{sum}").as_str())),
        ) {
            Ok(w) => {
                cloud.changed(e.owner(), w.entry());
                Ok(w.entry().etag().clone())
            }
            Err(StoreError::Precondition) => {
                let now = cloud.store.by_id_any(file).map_err(io_err)?;
                Err(WriteError::Conflict(now.etag().clone()))
            }
            Err(e) => Err(io_err(e).into()),
        }
    }

    fn list(&self, folder: FileId) -> io::Result<Vec<FileInfo>> {
        let cloud = self.cloud()?;
        let dir = cloud.store.by_id_any(folder).map_err(io_err)?;
        let items = cloud.store.list(dir.owner(), dir.path()).map_err(io_err)?;
        Ok(items
            .into_iter()
            .map(|e| Self::info(&e, Some(folder)))
            .collect())
    }
}
