//! Where the documents live: the trait a file store implements for the Office
//! host, and [`DirStore`], a plain folder.
//!
//! LosOS Cloud implements [`OfficeStore`] over its own store: `file_id` is
//! its integer file id, `version` its `ETag`, `user` the LosOS Login name, and
//! every call checks that person's access afresh, so a share taken away
//! mid-session stops the next save. [`DirStore`] is a folder everyone who
//! may sign in shares; the standalone `losos-office` binary and the tests use
//! it.

pub use losos_office_core::folder::CreateMode;

use losos_office_core::file_name::FileName;
use losos_office_core::folder::{FileVersion, FolderId, Sibling};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// What the Office host needs to know about a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileInfo {
    /// The file's name, extension included, no folder.
    pub name: String,
    pub size: u64,
    /// Changes on every write. An open editor compares it to tell whether the
    /// file changed underneath the document.
    pub version: String,
    pub modified: SystemTime,
    /// The owner's login.
    pub owner: String,
    /// Whether this person may change the file.
    pub writable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum StoreError {
    #[error("no such file")]
    NotFound,
    #[error("not allowed")]
    Forbidden,
    #[error("a file of that name exists")]
    Exists,
    #[error("that is not a valid file name")]
    InvalidName,
    #[error("{0}")]
    Io(String),
}

impl From<std::io::Error> for StoreError {
    fn from(e: std::io::Error) -> Self {
        match e.kind() {
            std::io::ErrorKind::NotFound => StoreError::NotFound,
            std::io::ErrorKind::PermissionDenied => StoreError::Forbidden,
            std::io::ErrorKind::AlreadyExists => StoreError::Exists,
            _ => StoreError::Io(e.to_string()),
        }
    }
}

/// A file store the Office host reads and writes through. Every call names the
/// person it is made for, and the store decides what they may do.
pub trait OfficeStore: Send + Sync {
    /// # Errors
    /// A file that is not there or cannot be read or written.
    fn stat(&self, user: &str, file_id: &str) -> Result<FileInfo, StoreError>;
    /// # Errors
    /// A file that is not there or cannot be read or written.
    fn read(&self, user: &str, file_id: &str) -> Result<Vec<u8>, StoreError>;
    /// Replace the file's contents. Answers the file as it is afterwards.
    /// # Errors
    /// A file that is not there or cannot be read or written.
    fn write(&self, user: &str, file_id: &str, bytes: &[u8]) -> Result<FileInfo, StoreError>;
    /// A new file named `name` in the folder `beside` is in ("Save as",
    /// "Export as"). Answers its id and what it is.
    /// # Errors
    /// A file that is not there or cannot be read or written.
    fn create(
        &self,
        user: &str,
        beside: &str,
        name: &str,
        bytes: &[u8],
        mode: CreateMode,
    ) -> Result<(String, FileInfo), StoreError>;
    /// Give the file a new name in the same folder. Answers its id, which a
    /// store whose ids follow names changes, and what it is now.
    /// # Errors
    /// A file that is not there or cannot be read or written.
    fn rename(
        &self,
        user: &str,
        file_id: &str,
        new_name: &str,
    ) -> Result<(String, FileInfo), StoreError>;
    /// Whether a file's id changes with its name. A rename in such a store
    /// would leave the open document pointing at nothing, so the editor does
    /// not offer one.
    fn ids_follow_names(&self) -> bool {
        false
    }
    /// A file in the folder of `beside`, named by a plain relative path (no
    /// `..`, not absolute). Stores that cannot read siblings refuse with
    /// [`StoreError::NotFound`].
    /// # Errors
    /// A file that is not there or cannot be read or written.
    fn read_beside(
        &self,
        _user: &str,
        _beside: &str,
        _relative: &str,
    ) -> Result<Vec<u8>, StoreError> {
        Err(StoreError::NotFound)
    }
}

/// Whether `name` can be a file name: one path component, no control
/// characters, at most 255 bytes, and not a dot file.
#[must_use]
pub fn valid_name(name: &str) -> bool {
    FileName::valid(name)
}

/// A folder on disk, shared by everyone who may sign in. A file's id is its
/// path under the folder, hex-encoded, so an id names one file and nothing
/// outside the folder can be named at all.
#[derive(Debug, Clone)]
pub struct DirStore {
    root: PathBuf,
    owner: String,
}

impl DirStore {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            owner: "losos".into(),
        }
    }

    /// The id of the file at `relative` (`/`-separated) under the folder.
    pub(crate) fn id_for(relative: &str) -> String {
        FolderId::of(relative)
    }

    fn path(&self, id: &str) -> Result<PathBuf, StoreError> {
        let parts = FolderId::components(id).ok_or(StoreError::NotFound)?;
        Self::plain_file(self.root.clone(), &parts)
    }

    /// The plain file `parts` under `folder`. A symlink could point anywhere,
    /// a folder on the way as much as the file itself: every step must be a
    /// real folder, the last a plain file, as [`Self::list`] sees them.
    fn plain_file(folder: PathBuf, parts: &[String]) -> Result<PathBuf, StoreError> {
        let mut path = folder;
        let mut parts = parts.iter().peekable();
        while let Some(part) = parts.next() {
            path.push(part);
            let kind = std::fs::symlink_metadata(&path)?.file_type();
            let fits = if parts.peek().is_some() {
                kind.is_dir()
            } else {
                kind.is_file()
            };
            if !fits {
                return Err(StoreError::NotFound);
            }
        }
        Ok(path)
    }

    /// The folder the file `id` is in.
    fn folder_of(&self, id: &str) -> Result<PathBuf, StoreError> {
        Ok(self
            .path(id)?
            .parent()
            .map_or_else(|| self.root.clone(), Path::to_path_buf))
    }

    fn info(&self, path: &Path) -> Result<FileInfo, StoreError> {
        let meta = std::fs::metadata(path)?;
        let modified = meta.modified()?;
        let nanos = modified
            .duration_since(SystemTime::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        Ok(FileInfo {
            name: path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default()
                .to_string(),
            size: meta.len(),
            version: FileVersion::of(nanos, meta.len()),
            modified,
            owner: self.owner.clone(),
            writable: !meta.permissions().readonly(),
        })
    }

    /// Every file under the folder, with its id and its folder (`/`-separated,
    /// empty at the top), sorted by folder and name. Dot files, symlinks and
    /// names that could not be ids are left out, as [`Self::path`] would
    /// refuse them; so is anything more than eight folders down.
    pub(crate) fn list(&self) -> Result<Vec<Listed>, StoreError> {
        let mut out = Vec::new();
        self.walk(&self.root, "", 0, &mut out)?;
        out.sort_by(|a, b| (&a.folder, &a.info.name).cmp(&(&b.folder, &b.info.name)));
        Ok(out)
    }

    fn walk(
        &self,
        dir: &Path,
        folder: &str,
        depth: u32,
        out: &mut Vec<Listed>,
    ) -> Result<(), StoreError> {
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let Some(name) = entry.file_name().to_str().map(str::to_string) else {
                continue;
            };
            if !valid_name(&name) {
                continue;
            }
            let kind = entry.file_type()?;
            let path = entry.path();
            if kind.is_dir() && depth < 8 {
                let inner = if folder.is_empty() {
                    name
                } else {
                    format!("{folder}/{name}")
                };
                self.walk(&path, &inner, depth + 1, out)?;
            } else if kind.is_file() {
                out.push(Listed {
                    id: self.id_of(&path),
                    folder: folder.to_string(),
                    info: self.info(&path)?,
                });
            }
        }
        Ok(())
    }

    fn id_of(&self, path: &Path) -> String {
        let rel = path.strip_prefix(&self.root).unwrap_or(path);
        Self::id_for(&rel.to_string_lossy())
    }
}

/// One file in [`DirStore::list`].
#[derive(Debug, Clone)]
pub struct Listed {
    pub id: String,
    pub folder: String,
    pub info: FileInfo,
}

/// Write `bytes` to `path` all at once: a temporary file beside it, then a
/// rename, so a reader never sees half a document.
fn replace(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let dir = path.parent().unwrap_or(Path::new("."));
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("file");
    let tmp = dir.join(format!(".{name}.office-{}", std::process::id()));
    {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    if let Ok(meta) = std::fs::metadata(path) {
        let _ = std::fs::set_permissions(&tmp, meta.permissions());
    }
    std::fs::rename(&tmp, path)
}

impl OfficeStore for DirStore {
    fn ids_follow_names(&self) -> bool {
        true
    }

    fn stat(&self, _user: &str, file_id: &str) -> Result<FileInfo, StoreError> {
        self.info(&self.path(file_id)?)
    }

    fn read(&self, _user: &str, file_id: &str) -> Result<Vec<u8>, StoreError> {
        Ok(std::fs::read(self.path(file_id)?)?)
    }

    fn read_beside(
        &self,
        _user: &str,
        beside: &str,
        relative: &str,
    ) -> Result<Vec<u8>, StoreError> {
        let parts = Sibling::components(relative).ok_or(StoreError::InvalidName)?;
        let path = Self::plain_file(self.folder_of(beside)?, &parts)?;
        Ok(std::fs::read(path)?)
    }

    fn write(&self, _user: &str, file_id: &str, bytes: &[u8]) -> Result<FileInfo, StoreError> {
        let path = self.path(file_id)?;
        if !self.info(&path)?.writable {
            return Err(StoreError::Forbidden);
        }
        replace(&path, bytes)?;
        self.info(&path)
    }

    fn create(
        &self,
        _user: &str,
        beside: &str,
        name: &str,
        bytes: &[u8],
        mode: CreateMode,
    ) -> Result<(String, FileInfo), StoreError> {
        if !valid_name(name) {
            return Err(StoreError::InvalidName);
        }
        let dir = self.folder_of(beside)?;
        let free = mode
            .free_name(name, |candidate| dir.join(candidate).exists())
            .ok_or(StoreError::Exists)?;
        let path = dir.join(free);
        replace(&path, bytes)?;
        Ok((self.id_of(&path), self.info(&path)?))
    }

    fn rename(
        &self,
        _user: &str,
        file_id: &str,
        new_name: &str,
    ) -> Result<(String, FileInfo), StoreError> {
        if !valid_name(new_name) {
            return Err(StoreError::InvalidName);
        }
        let path = self.path(file_id)?;
        let to = path.with_file_name(new_name);
        if to != path && to.exists() {
            return Err(StoreError::Exists);
        }
        std::fs::rename(&path, &to)?;
        Ok((self.id_of(&to), self.info(&to)?))
    }
}

#[cfg(test)]
mod tests;
