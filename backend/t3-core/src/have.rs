//! How the worker tells what it has in a folder.

use alloc::vec::Vec;

use crate::pack::{Pack, Unpack};
use crate::{Broken, FilePath, Limit, Manifest, Stamp};

/// Part of what the worker has in one of the session's folders.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Have {
    root: FilePath,
    shared: bool,
    entries: Manifest,
}

impl Have {
    /// The frames that tell `manifest` for the folder `root`, at least one.
    /// `shared`: another session keeps the same folder in step.
    #[must_use]
    pub fn of(root: &FilePath, shared: bool, manifest: &Manifest) -> Vec<Self> {
        let empty = || Self {
            root: root.clone(),
            shared,
            entries: Manifest::default(),
        };
        let (mut frames, mut last, mut length) = (Vec::new(), empty(), 0);
        for (path, stamp) in manifest.each() {
            let entry = stamp.pack(Pack::default().text(path.bytes())).body();
            length += entry.len();
            if length > Limit::Frame.bytes() / 2 {
                frames.push(core::mem::replace(&mut last, empty()));
                length = entry.len();
            }
            last.entries.insert(path.clone(), stamp.clone());
        }
        frames.push(last);
        frames
    }

    /// The folder.
    #[must_use]
    pub fn root(&self) -> &FilePath {
        &self.root
    }

    /// Whether another session keeps it in step.
    #[must_use]
    pub fn is_shared(&self) -> bool {
        self.shared
    }

    /// How much there is to remember of it.
    #[must_use]
    pub fn weight(&self) -> usize {
        self.pack().len() + self.entries.each().count() * 128
    }

    /// What is there.
    #[must_use]
    pub fn entries(self) -> Manifest {
        self.entries
    }

    pub(crate) fn pack(&self) -> Vec<u8> {
        let mut pack = Pack::default()
            .text(self.root.bytes())
            .byte(self.shared.into());
        for (path, stamp) in self.entries.each() {
            pack = stamp.pack(pack.text(path.bytes()));
        }
        pack.body()
    }

    pub(crate) fn unpack(body: &mut Unpack<'_>) -> Result<Self, Broken> {
        let root = FilePath::new(body.text()?)?;
        let shared = body.byte()? != 0;
        let mut entries = Manifest::default();
        while !body.is_empty() {
            let path = FilePath::new(body.text()?)?;
            entries.insert(path, Stamp::unpack(body)?);
        }
        Ok(Self {
            root,
            shared,
            entries,
        })
    }
}
