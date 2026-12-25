//! What a person may do with a file and a peer in a room, and the room's
//! limits.

use serde::{Deserialize, Serialize};

/// What a person may do with a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Perm {
    None,
    Read,
    Edit,
}

/// What a peer may do in a room.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    Read,
    Write,
}

impl From<Perm> for Access {
    fn from(perm: Perm) -> Self {
        if perm == Perm::Edit {
            Access::Write
        } else {
            Access::Read
        }
    }
}

/// A peer's number in its room.
pub type PeerId = u64;

/// Why a message was not taken.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum Refused {
    #[error("message too large")]
    TooLarge,
    #[error("message does not decode")]
    Malformed,
    #[error("the text would grow past its limit")]
    TextTooLarge,
    #[error("no such peer")]
    Gone,
}

/// How much a room takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limit {
    /// The largest message a peer may send. An update of a whole 2 MiB file
    /// fits.
    Message,
    /// The largest text a document may grow to, in UTF-8 bytes.
    Text,
    /// Messages queued for one peer before it counts as gone.
    Queue,
}

impl Limit {
    #[must_use]
    pub const fn get(self) -> usize {
        match self {
            Limit::Message => 4 * 1024 * 1024,
            Limit::Text => 2 * 1024 * 1024,
            Limit::Queue => 256,
        }
    }

    /// Whether a peer may send this frame.
    ///
    /// # Errors
    /// [`Refused::TooLarge`] past the limit.
    pub fn frame(frame: &[u8]) -> Result<(), Refused> {
        if frame.len() > Limit::Message.get() {
            return Err(Refused::TooLarge);
        }
        Ok(())
    }

    /// Whether an update of `update` bytes may go into a text of `text`.
    ///
    /// # Errors
    /// [`Refused::TextTooLarge`] past the limit.
    pub fn growth(text: usize, update: usize) -> Result<(), Refused> {
        // An update cannot add more text than its own length, so this
        // bound refuses everything that could pass the limit, before any of
        // it is applied; there is no undoing half an update.
        if text + update > Limit::Text.get() {
            return Err(Refused::TextTooLarge);
        }
        Ok(())
    }
}
