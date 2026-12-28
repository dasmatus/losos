//! The files an app ships beside its Compose file.

use super::super::{content_hash::ContentHash, shipped_path::ShippedPath};
use crate::apps::Refusal;
use alloc::{
    collections::BTreeSet,
    format,
    string::{String, ToString},
    vec::Vec,
};
use core::fmt;

/// The folder an app came in, as whoever can open it reads it. Every path is
/// relative to the folder.
pub trait AppFolder {
    /// Why something in the folder could not be read; its text ends up in
    /// the sentence the owner reads.
    type Error: fmt::Display;

    /// The bytes of the file `path`.
    ///
    /// # Errors
    /// A file that is not there or cannot be read.
    fn read(&self, path: &str) -> Result<Vec<u8>, Self::Error>;

    /// Every file in the folder, at any depth, sorted.
    ///
    /// # Errors
    /// A folder that cannot be read.
    fn walk(&self) -> Result<Vec<String>, Self::Error>;

    /// Whether the owner of the file `path` may run it.
    ///
    /// # Errors
    /// A file that cannot be looked at.
    fn runs(&self, path: &str) -> Result<bool, Self::Error>;
}

/// The files of an app, which may have come with none.
pub struct Shipped<'a, Folder> {
    folder: Option<&'a Folder>,
}

impl<'a, Folder: AppFolder> Shipped<'a, Folder> {
    #[must_use]
    pub fn new(folder: Option<&'a Folder>) -> Self {
        Self { folder }
    }

    /// The bytes of the file `path`.
    ///
    /// # Errors
    /// A file that is not there or cannot be read.
    pub fn read(&self, path: &str) -> Result<Vec<u8>, Refusal> {
        let gone =
            |why: String| Refusal::new(format!("The app's file {path} could not be read ({why})."));
        let folder = self
            .folder
            .ok_or_else(|| gone("it came without files".into()))?;
        folder.read(path).map_err(|error| gone(error.to_string()))
    }

    /// The files at or below the mounted paths, so a file that is only a
    /// secret, a config or settings is never laid out for a mount.
    ///
    /// # Errors
    /// A folder that cannot be read.
    pub fn under(&self, mounted: &BTreeSet<String>) -> Result<Vec<String>, Folder::Error> {
        let mut files = self.folder.map_or(Ok(Vec::new()), AppFolder::walk)?;
        files.retain(|file| {
            mounted
                .iter()
                .any(|place| ShippedPath::is_at_or_under(file, place))
        });
        Ok(files)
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
        let unread = |error: Folder::Error| {
            Refusal::new(format!("The app's files could not be read ({error})."))
        };
        let mut all = Vec::new();
        for file in self.under(mounted).map_err(unread)? {
            let runs = self
                .folder
                .map_or(Ok(false), |folder| folder.runs(&file))
                .map_err(unread)?;
            let hash = ContentHash::of(&self.read(&file)?);
            all.push(format!("{} {runs} {file}\0", hash.full()));
        }
        Ok(Some(
            ContentHash::of(all.concat().as_bytes()).short().to_string(),
        ))
    }
}
