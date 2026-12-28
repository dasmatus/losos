//! Chat rooms of LosOS Office documents.
//!
//! A document's room is made on demand: the first comment, or the first
//! moment two people are in the document together. lososd keeps which room
//! is whose in `office-rooms.json` beside its state, and the room's members
//! are the document's owner and everyone a mesh share gives access to it.
//! The room is encrypted, named after the document, and LosOS Office's
//! account ([`OFFICE_BOT`]) is in it to post the comment events.
//!
//! A comment is a custom Matrix event, [`COMMENT_EVENT`]. Its link is an
//! anchor into the document's marked text: a `#comment-<id>` hash, where
//! `<id>` is the stable id of the `<Comment>` mark. The mark stays in the
//! shared document, so the anchor does not move when other people edit.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

mod comment;
mod viewers;

pub use comment::Comment;
pub use viewers::Viewers;

/// The event type a document comment is posted as.
pub const COMMENT_EVENT: &str = "org.losos.office.comment";
/// The account that posts them, made the first time.
pub const OFFICE_BOT: &str = "losos-office";
/// The display name of the account that posts the events.
pub const OFFICE_BOT_NAME: &str = "LosOS Office";

/// Which room lososd made for which document, keyed by cloud file id.
pub struct Rooms {
    path: PathBuf,
    lock: Mutex<()>,
}

impl Rooms {
    #[must_use]
    pub fn from_env() -> Rooms {
        Rooms::at(std::env::var_os("LOSOS_OFFICE_ROOMS_FILE").map_or_else(
            || PathBuf::from("/var/lib/losos/office-rooms.json"),
            PathBuf::from,
        ))
    }

    #[must_use]
    pub fn at(path: PathBuf) -> Rooms {
        Rooms {
            path,
            lock: Mutex::new(()),
        }
    }

    fn read(&self) -> BTreeMap<String, String> {
        std::fs::read(&self.path)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    /// The room lososd made for `file_id`.
    pub fn get(&self, file_id: i64) -> Option<String> {
        let _held = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        self.read().get(&file_id.to_string()).cloned()
    }

    /// Every room lososd made, for a membership sync after access changes.
    pub fn all(&self) -> BTreeMap<i64, String> {
        self.read()
            .into_iter()
            .filter_map(|(id, room)| id.parse::<i64>().ok().map(|id| (id, room)))
            .collect()
    }

    /// Remember the room of `file_id`.
    /// # Errors
    /// When the rooms file cannot be written.
    pub fn set(&self, file_id: i64, room: &str) -> anyhow::Result<()> {
        let _held = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        let mut all = self.read();
        all.insert(file_id.to_string(), room.to_string());
        let tmp = self.path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(&all)?)?;
        std::fs::rename(&tmp, &self.path)?;
        Ok(())
    }
}

/// Ask LosOS Cloud who may see a document: its name, and the Matrix ids of
/// its owner and everyone with a share of it.
/// # Errors
/// When Cloud does not answer or has no such document.
pub fn access(
    file_id: i64,
    owner_id: &str,
    server: &str,
) -> anyhow::Result<(String, BTreeSet<String>)> {
    let socket = std::env::var_os("LOSOS_CLOUD_VIEWERS_SOCKET").map_or_else(
        || PathBuf::from("/run/losos-cloud-viewers/ask.sock"),
        PathBuf::from,
    );
    let viewers = Viewers::ask(&socket, file_id)?;
    let ids = viewers.ids(owner_id, server);
    Ok((viewers.into_name(), ids))
}

/// A mark id is made in the page and only ever travels in a hash and a
/// prop: keep it to a short, plain name so neither needs more encoding.
#[must_use]
pub(crate) fn plain_anchor(anchor: &str) -> bool {
    !anchor.is_empty()
        && anchor.len() <= 80
        && anchor
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

#[cfg(test)]
mod tests;
