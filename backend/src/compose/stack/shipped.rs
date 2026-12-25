//! The files an app ships beside its Compose file.

use super::super::Tree;
use crate::apps::Refusal;
use std::collections::BTreeSet;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

/// The folder the app came in, which only root writes.
pub struct Shipped {
    root: Option<PathBuf>,
}

impl Shipped {
    #[must_use]
    pub fn new(root: Option<&Path>) -> Self {
        Self {
            root: root.map(Path::to_path_buf),
        }
    }

    /// The bytes of the file `rel`.
    ///
    /// # Errors
    /// A file that is not there or cannot be read.
    pub fn read(&self, rel: &str) -> Result<Vec<u8>, Refusal> {
        let gone =
            |why: String| Refusal(format!("The app's file {rel} could not be read ({why})."));
        let root = self
            .root
            .as_ref()
            .ok_or_else(|| gone("it came without files".into()))?;
        std::fs::read(root.join(rel)).map_err(|e| gone(e.to_string()))
    }

    /// The files at or below the mounted paths, so a file that is only a
    /// secret, a config or settings is never laid out for a mount.
    ///
    /// # Errors
    /// A folder that cannot be read.
    pub fn under(&self, mounted: &BTreeSet<String>) -> std::io::Result<Vec<String>> {
        let Some(root) = &self.root else {
            return Ok(Vec::new());
        };
        let mut files = Tree::walk(root)?;
        files.retain(|file| {
            mounted
                .iter()
                .any(|at| at.is_empty() || Path::new(file).starts_with(at))
        });
        Ok(files)
    }

    /// Whether the app's owner may run the file `rel`.
    pub(super) fn is_program(path: &Path) -> std::io::Result<bool> {
        Ok(std::fs::metadata(path)?.permissions().mode() & 0o100 != 0)
    }

    /// A name for what the mounted files hold: their paths, their bytes and
    /// whether each may run. None when nothing is mounted.
    ///
    /// # Errors
    /// A file that cannot be read.
    pub fn version(&self, mounted: &BTreeSet<String>) -> Result<Option<String>, Refusal> {
        if mounted.is_empty() {
            return Ok(None);
        }
        let unread =
            |e: std::io::Error| Refusal(format!("The app's files could not be read ({e})."));
        let mut all = Vec::new();
        for file in self.under(mounted).map_err(unread)? {
            let path = self.root.as_deref().unwrap_or(Path::new("")).join(&file);
            let runs = Self::is_program(&path).map_err(unread)?;
            let hash = crate::cloud::util::sha256_hex(&self.read(&file)?);
            all.extend(format!("{hash} {runs} {file}\0").into_bytes());
        }
        Ok(Some(crate::cloud::util::sha256_hex(&all)[..16].to_string()))
    }
}
