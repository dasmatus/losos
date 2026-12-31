//! What a volume's writer asks of the boxes that hold its copies, and what
//! they answer. [`crate::codec`] has the bytes both travel as.

use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use crate::block::{Block, Version};
use crate::record::Record;
use crate::scope::Scope;
use crate::state::{About, State};

/// One request to a box about its copies.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "ask", rename_all = "kebab-case")]
pub enum Request {
    /// The box itself: its name, its paired boxes, whether it takes copies.
    About,
    /// Every volume the box holds a copy of.
    List,
    /// The volume of this name, if the box holds a copy.
    Find { name: String },
    /// Hold a new, empty copy.
    Create { record: Record },
    /// Delete the copy; refused while another box writes the volume.
    Remove { volume: Holder },
    /// Whether this box was told to delete the volume with this id.
    Deleted { id: String },
    /// Take writes only from this epoch on, if the copy is still at `over`.
    Promise { volume: Holder, over: u32 },
    /// Still here; keeps the lease.
    Renew { volume: Holder },
    /// The writer unmounted; the lease ends now.
    Release { volume: Holder },
    /// Move the copy from one version to the next with the blocks sent.
    Commit {
        volume: Holder,
        from: Version,
        to: Version,
    },
    /// These blocks, with their stamps.
    Read { volume: Holder, blocks: Vec<u64> },
    /// The stamps past a place, in order, without data.
    Stamps {
        volume: Holder,
        after: (Version, u64),
    },
    /// Which of these blocks the copy never had written.
    Lacks { volume: Holder, blocks: Vec<u64> },
    /// Put blocks aside for a copy that is catching up. The first of a turn
    /// drops what an earlier one left, and ends it.
    Stage {
        volume: Holder,
        turn: u64,
        first: bool,
    },
    /// Take what the turn put aside, forget these blocks, stand at `to`.
    Adopt {
        volume: Holder,
        turn: u64,
        to: Version,
        forget: Vec<u64>,
    },
}

impl Request {
    /// The volume and the writer a request is about, if it names one.
    #[must_use]
    pub fn volume(&self) -> Option<&Holder> {
        match self {
            Self::About
            | Self::Deleted { .. }
            | Self::List
            | Self::Find { .. }
            | Self::Create { .. } => None,
            Self::Remove { volume }
            | Self::Promise { volume, .. }
            | Self::Renew { volume }
            | Self::Release { volume }
            | Self::Commit { volume, .. }
            | Self::Read { volume, .. }
            | Self::Stamps { volume, .. }
            | Self::Lacks { volume, .. }
            | Self::Stage { volume, .. }
            | Self::Adopt { volume, .. } => Some(volume),
        }
    }

    /// [`Request::volume`], to name it otherwise.
    pub fn volume_mut(&mut self) -> Option<&mut Holder> {
        match self {
            Self::About
            | Self::Deleted { .. }
            | Self::List
            | Self::Find { .. }
            | Self::Create { .. } => None,
            Self::Remove { volume }
            | Self::Promise { volume, .. }
            | Self::Renew { volume }
            | Self::Release { volume }
            | Self::Commit { volume, .. }
            | Self::Read { volume, .. }
            | Self::Stamps { volume, .. }
            | Self::Lacks { volume, .. }
            | Self::Stage { volume, .. }
            | Self::Adopt { volume, .. } => Some(volume),
        }
    }

    /// Whether the box that is asked needs more space for it.
    #[must_use]
    pub fn grows(&self) -> bool {
        matches!(
            self,
            Self::Create { .. } | Self::Commit { .. } | Self::Stage { .. }
        )
    }

    /// Whether it is about a volume filed as another box's.
    #[must_use]
    pub fn is_scoped(&self) -> bool {
        let name = match self {
            Self::Create { record } => Some(record.name()),
            other => other.volume().map(Holder::name),
        };
        name.is_some_and(|name| Scope::is_scoped(name))
    }
}

/// Who asks: the volume, the box writing it and the epoch it holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, set(epoch, name), with(epoch), build)]
pub struct Holder {
    name: String,
    id: String,
    writer: String,
    epoch: u32,
}

/// A box's answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "answer", rename_all = "kebab-case")]
pub enum Reply {
    About(About),
    Volumes {
        records: Vec<Record>,
    },
    Found {
        state: Option<State>,
    },
    /// Done; the version the copy stands at.
    Done {
        version: Version,
    },
    /// The copy stands elsewhere than the commit starts from.
    Behind {
        version: Version,
    },
    /// A newer epoch was promised to this writer.
    Fenced {
        epoch: u32,
        writer: String,
    },
    /// The blocks that follow.
    Blocks,
    /// The box holds no such copy.
    Missing,
    Refused {
        why: String,
    },
    /// The copy cannot be made: another volume has its name here.
    Taken,
}

/// A request or a reply with the blocks that go with it.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, take, parts, new)]
pub struct Message<Head> {
    head: Head,
    blocks: Vec<Block>,
}

impl<Head> From<Head> for Message<Head> {
    fn from(head: Head) -> Self {
        Self {
            head,
            blocks: Vec::new(),
        }
    }
}
