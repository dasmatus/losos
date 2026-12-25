//! Sealed objects as files, one per id, under a person's folder:
//! `<root>/<person>/<first two hex digits>/<the rest>`. A file is written
//! to a temporary name and renamed, so a crash leaves no half object.

use std::fmt::Write as _;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use losos_hivemind::{Error, ObjectId, Store};

/// One person's objects on this box.
#[derive(Debug, Clone)]
pub struct FileStore {
    dir: PathBuf,
}

impl FileStore {
    /// The store of `person` (a hex id, never a name) under `root`.
    #[must_use]
    pub fn new(root: &Path, person: &str) -> Self {
        Self {
            dir: root.join(person),
        }
    }

    fn path(&self, id: &ObjectId) -> PathBuf {
        let hex = id
            .bytes()
            .iter()
            .fold(String::with_capacity(64), |mut out, b| {
                let _ = write!(out, "{b:02x}");
                out
            });
        self.dir.join(&hex[..2]).join(&hex[2..])
    }

    /// Delete everything of this person here.
    ///
    /// # Errors
    /// The filesystem's, except that a missing folder is fine.
    pub fn drop_all(&self) -> std::io::Result<()> {
        match fs::remove_dir_all(&self.dir) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            other => other,
        }
    }

    fn write(&self, id: &ObjectId, sealed: &[u8]) -> std::io::Result<()> {
        let path = self.path(id);
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension("tmp");
        let mut f = fs::File::create(&tmp)?;
        f.write_all(sealed)?;
        f.sync_data()?;
        fs::rename(tmp, path)
    }
}

impl Store for FileStore {
    fn has(&self, id: &ObjectId) -> bool {
        self.path(id).is_file()
    }

    fn get(&self, id: &ObjectId) -> Option<Vec<u8>> {
        fs::read(self.path(id)).ok()
    }

    fn put(&mut self, id: ObjectId, sealed: Vec<u8>) -> Result<(), Error> {
        if self.has(&id) {
            return Ok(());
        }
        self.write(&id, &sealed).map_err(|_| Error::Storage)
    }
}
