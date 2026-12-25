//! What is in a folder, as one end sees it, and how two ends differ.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use sha2::{Digest as _, Sha256};

use crate::pack::{Pack, Unpack};
use crate::{Broken, FilePath};

/// What a path is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    /// A folder. Its own time says nothing, so it is left out.
    Folder,
    /// A file of `size` bytes, last changed at `changed`, in nanoseconds.
    File { size: u64, changed: i64 },
    /// A symlink and where it points, never followed.
    Link { target: Vec<u8> },
}

/// One path as it stands: when two stamps are alike, so are the files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stamp {
    mode: u16,
    kind: Kind,
}

impl Stamp {
    /// A stamp with the permissions of `mode`. The bits that would lend
    /// somebody's rights (set-uid and its like) are dropped.
    #[must_use]
    pub fn new(mode: u32, kind: Kind) -> Self {
        let mode = match kind {
            Kind::Link { .. } => 0,
            Kind::Folder | Kind::File { .. } => u16::try_from(mode & 0o777).unwrap_or(0),
        };
        Self { mode, kind }
    }

    /// What it is.
    #[must_use]
    pub fn kind(&self) -> &Kind {
        &self.kind
    }

    /// The permission bits.
    #[must_use]
    pub fn mode(&self) -> u32 {
        self.mode.into()
    }

    /// Whether it is a folder.
    #[must_use]
    pub fn is_folder(&self) -> bool {
        self.kind == Kind::Folder
    }

    /// When a file was last changed.
    #[must_use]
    pub fn changed(&self) -> Option<i64> {
        match self.kind {
            Kind::File { changed, .. } => Some(changed),
            Kind::Folder | Kind::Link { .. } => None,
        }
    }

    /// Whether this is a file that was changed after `other`.
    #[must_use]
    pub fn is_newer(&self, other: &Self) -> bool {
        self.changed()
            .zip(other.changed())
            .is_some_and(|(mine, theirs)| mine > theirs)
    }

    pub(crate) fn pack(&self, pack: Pack) -> Pack {
        let pack = pack.short(self.mode);
        match &self.kind {
            Kind::Folder => pack.byte(0),
            Kind::File { size, changed } => pack.byte(1).long(*size).rest(&changed.to_be_bytes()),
            Kind::Link { target } => pack.byte(2).text(target),
        }
    }

    pub(crate) fn unpack(body: &mut Unpack<'_>) -> Result<Self, Broken> {
        let mode = body.short()?;
        let kind = match body.byte()? {
            0 => Kind::Folder,
            1 => Kind::File {
                size: body.long()?,
                changed: i64::from_be_bytes(body.array()?),
            },
            2 => Kind::Link {
                target: body.text()?,
            },
            _ => return Err(Broken::Unreadable),
        };
        Ok(Self::new(mode.into(), kind))
    }
}

/// Every path of a folder with its stamp.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Manifest(BTreeMap<FilePath, Stamp>);

impl Manifest {
    /// Note `stamp` for `path`.
    pub fn insert(&mut self, path: FilePath, stamp: Stamp) {
        self.0.insert(path, stamp);
    }

    /// The stamp of a path that is there.
    #[must_use]
    pub fn get(&self, path: &FilePath) -> Option<&Stamp> {
        self.0.get(path)
    }

    /// Every path with its stamp, folders before what is in them.
    pub fn each(&self) -> impl Iterator<Item = (&FilePath, &Stamp)> {
        self.0.iter()
    }

    /// Add everything of `other`.
    pub fn extend(&mut self, other: Self) {
        self.0.extend(other.0);
    }

    /// One digest over all of it: alike only when the folders are.
    #[must_use]
    pub fn digest(&self) -> [u8; 32] {
        let mut hash = Sha256::new();
        for (path, stamp) in &self.0 {
            hash.update(stamp.pack(Pack::default().text(path.bytes())).body());
        }
        hash.finalize().into()
    }

    /// What has to be sent so that the worker's copy becomes the edge's
    /// (`self`). In a folder that another session keeps in step (`shared`),
    /// what is newer or only at the worker is on its way here, and stays.
    #[must_use]
    pub fn compare(&self, worker: &Self, shared: bool) -> Compared {
        let mut compared = Compared::default();
        for (path, mine) in &self.0 {
            match worker.get(path) {
                Some(theirs) if theirs == mine => {}
                Some(theirs) if shared && !mine.is_newer(theirs) => {}
                Some(theirs) => compared.send(path, Some(theirs)),
                None => compared.send(path, None),
            }
        }
        let extra = worker.0.iter().filter(|(path, _)| self.get(path).is_none());
        for (path, theirs) in extra.filter(|_| !shared) {
            compared.send(path, Some(theirs));
        }
        compared
    }
}

/// The paths that differ, with what the worker has there.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Compared(Vec<(FilePath, Option<Stamp>)>);

impl Compared {
    fn send(&mut self, path: &FilePath, theirs: Option<&Stamp>) {
        self.0.push((path.clone(), theirs.cloned()));
    }

    /// Each path to send, and the worker's stamp of it.
    #[must_use]
    pub fn paths(self) -> Vec<(FilePath, Option<Stamp>)> {
        self.0
    }
}
