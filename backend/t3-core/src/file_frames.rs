//! The frames that carry files.

use alloc::vec::Vec;

use crate::pack::{Pack, Unpack};
use crate::{Broken, FilePath, Stamp};

/// A path that changed. A file's [`Piece`]s follow; a folder or a symlink is
/// done with this.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Put {
    path: FilePath,
    base: Option<Stamp>,
    stamp: Stamp,
    whole: bool,
}

impl Put {
    /// `base` is what the sender last knew the other end to have there.
    /// Not `whole`: blocks that are not sent are as they were in `base`.
    #[must_use]
    pub fn new(path: FilePath, base: Option<Stamp>, stamp: Stamp, whole: bool) -> Self {
        Self {
            path,
            base,
            stamp,
            whole,
        }
    }

    /// The path.
    #[must_use]
    pub fn path(&self) -> &FilePath {
        &self.path
    }

    /// What the sender knew the receiver to have.
    #[must_use]
    pub fn base(&self) -> Option<&Stamp> {
        self.base.as_ref()
    }

    /// What it is now.
    #[must_use]
    pub fn stamp(&self) -> &Stamp {
        &self.stamp
    }

    /// Whether every block follows.
    #[must_use]
    pub fn is_whole(&self) -> bool {
        self.whole
    }

    pub(crate) fn pack(&self) -> Vec<u8> {
        let pack = Pack::default()
            .text(self.path.bytes())
            .byte(self.whole.into());
        let pack = Base::pack(self.base.as_ref(), pack);
        self.stamp.pack(pack).body()
    }

    pub(crate) fn unpack(body: &mut Unpack<'_>) -> Result<Self, Broken> {
        let path = FilePath::new(body.text()?)?;
        let whole = body.byte()? != 0;
        let base = Base::unpack(body)?;
        Ok(Self::new(path, base, Stamp::unpack(body)?, whole))
    }
}

/// A path that is gone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gone {
    path: FilePath,
    base: Option<Stamp>,
}

impl Gone {
    /// `base` as in [`Put::new`].
    #[must_use]
    pub fn new(path: FilePath, base: Option<Stamp>) -> Self {
        Self { path, base }
    }

    /// The path.
    #[must_use]
    pub fn path(&self) -> &FilePath {
        &self.path
    }

    /// What the sender knew the receiver to have.
    #[must_use]
    pub fn base(&self) -> Option<&Stamp> {
        self.base.as_ref()
    }

    pub(crate) fn pack(&self) -> Vec<u8> {
        Base::pack(self.base.as_ref(), Pack::default().text(self.path.bytes())).body()
    }

    pub(crate) fn unpack(body: &mut Unpack<'_>) -> Result<Self, Broken> {
        let path = FilePath::new(body.text()?)?;
        Ok(Self::new(path, Base::unpack(body)?))
    }
}

struct Base;

impl Base {
    fn pack(base: Option<&Stamp>, pack: Pack) -> Pack {
        match base {
            Some(stamp) => stamp.pack(pack.byte(1)),
            None => pack.byte(0),
        }
    }

    fn unpack(body: &mut Unpack<'_>) -> Result<Option<Stamp>, Broken> {
        match body.byte()? {
            0 => Ok(None),
            1 => Stamp::unpack(body).map(Some),
            _ => Err(Broken::Unreadable),
        }
    }
}

/// A part of the file of the last [`Put`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Piece {
    /// Bytes that belong at this place.
    Bytes { at: u64, bytes: Vec<u8> },
    /// Nothing follows, and the whole file has this digest.
    End([u8; 32]),
}

impl Piece {
    pub(crate) fn pack(&self) -> Vec<u8> {
        match self {
            Self::Bytes { at, bytes } => Pack::default().byte(0).long(*at).rest(bytes).body(),
            Self::End(digest) => Pack::default().byte(1).rest(digest).body(),
        }
    }

    pub(crate) fn unpack(body: &mut Unpack<'_>) -> Result<Self, Broken> {
        match body.byte()? {
            0 => Ok(Self::Bytes {
                at: body.long()?,
                bytes: body.rest(),
            }),
            1 => Ok(Self::End(body.array()?)),
            _ => Err(Broken::Unreadable),
        }
    }
}
