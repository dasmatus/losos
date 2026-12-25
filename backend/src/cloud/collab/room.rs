//! One shared document and the people (or boxes) connected to it.
//!
//! A room holds a Yjs document with one text, `content`, and speaks the y-sync
//! protocol (the one `y-websocket` speaks) with every peer that joined it. A
//! peer is anything that sends and receives encoded [`Message`]s: a browser
//! over a WebSocket, or another box's copy of the same document over the mesh
//! link. The room does not know which; it only knows what each peer may do.
//!
//! What the room enforces, because a peer can be another person's box:
//!
//!   * a read-only peer's edits are dropped, its sync answers included;
//!   * an update must decode and stay under [`MAX_MESSAGE`] bytes, and the
//!     text under [`MAX_TEXT`] bytes after it, or it is refused whole;
//!   * a presence entry (cursor, name) belongs to the peer that first sent
//!     it, so one peer cannot move or remove another's cursor;
//!   * a peer whose queue is full is dropped and resyncs when it comes back,
//!     instead of the room buffering for it without limit.
//!
//! Updates are idempotent and commute, so the room forwards what it applied
//! as it came, and a message seen twice or out of order does no harm.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

pub use losos_cloud_core::collab::{Access, PeerId, Refused};
use losos_cloud_core::collab::{Cursor as Seen, Limit, Presence};
use tokio::sync::{mpsc, watch};
use yrs::encoding::read::Cursor;
use yrs::sync::awareness::AwarenessUpdateEntry;
use yrs::sync::{AwarenessUpdate, Message, MessageReader, SyncMessage};
use yrs::updates::decoder::{Decode, DecoderV1};
use yrs::updates::encoder::Encode;
use yrs::{ClientID, Doc, GetString, OffsetKind, Options, ReadTxn, StateVector, Text, TextRef};
use yrs::{Transact, Update};

/// The name of the one text in every document, the same in the browser.
pub const TEXT: &str = "content";
/// The largest message a peer may send. An update of a whole 2 MiB file fits.
pub const MAX_MESSAGE: usize = Limit::Message.get();
/// The largest text a document may grow to, in UTF-8 bytes.
pub const MAX_TEXT: usize = Limit::Text.get();
/// Messages queued for one peer before it counts as gone.
pub const QUEUE: usize = Limit::Queue.get();

struct Peer {
    tx: mpsc::Sender<Vec<u8>>,
    access: Access,
}

struct Inner {
    doc: Doc,
    text: TextRef,
    peers: HashMap<PeerId, Peer>,
    presence: Presence,
    next: PeerId,
}

/// One document and its peers.
pub struct Room {
    inner: Mutex<Inner>,
    /// Counts applied changes; a saver waits on it.
    revision: watch::Sender<u64>,
}

impl Default for Room {
    fn default() -> Self {
        Self::new()
    }
}

impl Room {
    /// An empty document.
    #[must_use]
    pub fn new() -> Self {
        // Yjs in the browser counts text positions in UTF-16 code units; the
        // box must count the same way or its own edits land off by a few.
        let doc = Doc::with_options(Options {
            offset_kind: OffsetKind::Utf16,
            ..Options::default()
        });
        let text = doc.get_or_insert_text(TEXT);
        let (revision, _) = watch::channel(0);
        Room {
            inner: Mutex::new(Inner {
                doc,
                text,
                peers: HashMap::new(),
                presence: Presence::default(),
                next: 1,
            }),
            revision,
        }
    }

    /// A document from its saved state (`encode_state`), or `None` if the
    /// bytes do not decode.
    pub(crate) fn from_state(state: &[u8]) -> Option<Self> {
        let room = Room::new();
        let update = Update::decode_v1(state).ok()?;
        {
            let inner = room.lock();
            let mut txn = inner.doc.transact_mut();
            txn.apply_update(update).ok()?;
        }
        Some(room)
    }

    /// A document holding `text` and nothing else.
    pub(crate) fn from_text(text: &str) -> Self {
        let room = Room::new();
        {
            let inner = room.lock();
            let mut txn = inner.doc.transact_mut();
            inner.text.insert(&mut txn, 0, text);
        }
        room
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The text as it stands.
    pub fn text(&self) -> String {
        let inner = self.lock();
        let txn = inner.doc.transact();
        inner.text.get_string(&txn)
    }

    /// The whole document, to save and to load with [`Room::from_state`].
    pub fn encode_state(&self) -> Vec<u8> {
        let inner = self.lock();
        let txn = inner.doc.transact();
        txn.encode_state_as_update_v1(&StateVector::default())
    }

    /// A receiver that changes every time the text may have changed.
    pub fn watch(&self) -> watch::Receiver<u64> {
        self.revision.subscribe()
    }

    /// How many peers are connected.
    pub fn peers(&self) -> usize {
        self.lock().peers.len()
    }

    /// Connect a peer. It is sent this side's state vector, so it answers
    /// with what the room lacks, and everyone's presence.
    pub fn join(&self, access: Access) -> (PeerId, mpsc::Receiver<Vec<u8>>) {
        let (tx, rx) = mpsc::channel(QUEUE);
        let mut inner = self.lock();
        let id = inner.next;
        inner.next += 1;
        let sv = inner.doc.transact().state_vector();
        let _ = tx.try_send(Message::Sync(SyncMessage::SyncStep1(sv)).encode_v1());
        if !inner.presence.is_empty() {
            let _ = tx.try_send(Self::awareness(inner.presence.all()));
        }
        inner.peers.insert(id, Peer { tx, access });
        (id, rx)
    }

    /// Disconnect everyone, as when the document is taken away.
    pub fn close_all(&self) {
        let mut inner = self.lock();
        inner.peers.clear();
        inner.presence.clear();
    }

    /// Change what a connected peer may do (a share went read-only).
    pub fn set_access(&self, peer: PeerId, access: Access) {
        if let Some(p) = self.lock().peers.get_mut(&peer) {
            p.access = access;
        }
    }

    /// Disconnect a peer and clear its cursors for everyone else.
    pub fn leave(&self, peer: PeerId) {
        let mut inner = self.lock();
        inner.peers.remove(&peer);
        let gone = inner.presence.leave(peer);
        if gone.is_empty() {
            return;
        }
        let msg = Self::awareness(gone);
        Self::broadcast(&mut inner, None, &msg);
    }

    /// An awareness message holding these clients' entries.
    fn awareness(entries: impl IntoIterator<Item = (u64, Seen)>) -> Vec<u8> {
        let clients = entries
            .into_iter()
            .map(|(client, seen)| {
                let (clock, json) = seen.into_parts();
                (ClientID::new(client), AwarenessUpdateEntry { clock, json })
            })
            .collect();
        Message::Awareness(AwarenessUpdate { clients }).encode_v1()
    }

    /// Take one frame from a peer: one or more encoded messages.
    /// # Errors
    /// When the work it names fails; the error says why.
    pub fn receive(&self, peer: PeerId, frame: &[u8]) -> Result<(), Refused> {
        Limit::frame(frame)?;
        let messages = decode_all(frame).ok_or(Refused::Malformed)?;
        let mut inner = self.lock();
        let access = inner.peers.get(&peer).ok_or(Refused::Gone)?.access;
        let mut changed = false;
        for message in messages {
            match message {
                Message::Sync(SyncMessage::SyncStep1(sv)) => {
                    let diff = inner.doc.transact().encode_diff_v1(&sv);
                    let reply = Message::Sync(SyncMessage::SyncStep2(diff)).encode_v1();
                    Self::send(&mut inner, peer, reply);
                }
                Message::Sync(SyncMessage::SyncStep2(update) | SyncMessage::Update(update)) => {
                    if access == Access::Read {
                        continue;
                    }
                    if Self::apply(&mut inner, &update)? {
                        changed = true;
                        let out = Message::Sync(SyncMessage::Update(update)).encode_v1();
                        Self::broadcast(&mut inner, Some(peer), &out);
                    }
                }
                Message::Awareness(update) => {
                    let mut clients = update.clients;
                    clients.retain(|client, entry| {
                        let seen = Seen::new(entry.clock, entry.json.clone());
                        inner.presence.take(peer, client.get(), &seen)
                    });
                    if !clients.is_empty() {
                        let out = Message::Awareness(AwarenessUpdate { clients }).encode_v1();
                        Self::broadcast(&mut inner, Some(peer), &out);
                    }
                }
                Message::AwarenessQuery | Message::Auth(_) | Message::Custom(..) => {}
            }
        }
        drop(inner);
        if changed {
            self.revision.send_modify(|r| *r += 1);
        }
        Ok(())
    }

    /// Make the text read `new`, as the smallest edits a line diff finds,
    /// and send them to every peer. The update, or `None` if the text
    /// already read `new`.
    pub fn replace_text(&self, new: &str) -> Option<Vec<u8>> {
        let mut inner = self.lock();
        let update = {
            let inner = &*inner;
            let mut txn = inner.doc.transact_mut();
            let old = inner.text.get_string(&txn);
            if old == new {
                return None;
            }
            for edit in super::diff::edits(&old, new).into_iter().rev() {
                if edit.delete() > 0 {
                    inner.text.remove_range(&mut txn, edit.at(), edit.delete());
                }
                if !edit.insert().is_empty() {
                    inner.text.insert(&mut txn, edit.at(), edit.insert());
                }
            }
            txn.encode_update_v1()
        };
        let out = Message::Sync(SyncMessage::Update(update.clone())).encode_v1();
        Self::broadcast(&mut inner, None, &out);
        drop(inner);
        self.revision.send_modify(|r| *r += 1);
        Some(update)
    }

    /// Fold in a version of the file written outside the editor.
    ///
    /// `base` is the state this room had when its text last matched the
    /// file. The new version is applied as edits to a copy of that state,
    /// and the copy's update merged here, so it lands as one more person's
    /// concurrent edit and whatever was typed since `base` survives.
    ///
    /// Returns the copy's state, whose text is `theirs`: the caller's next
    /// base. Merging the same version twice from the same base would be two
    /// people making the same edit. `None` if the merge was refused (the
    /// text would pass its limit).
    pub fn merge_external(&self, base: &[u8], theirs: &str) -> Option<Vec<u8>> {
        let fork = Room::from_state(base).unwrap_or_default();
        let update = fork.replace_text(theirs);
        let fork_state = fork.encode_state();
        let Some(update) = update else {
            return Some(fork_state);
        };
        let mut inner = self.lock();
        if Self::apply(&mut inner, &update).is_err() {
            return None;
        }
        let out = Message::Sync(SyncMessage::Update(update)).encode_v1();
        Self::broadcast(&mut inner, None, &out);
        drop(inner);
        self.revision.send_modify(|r| *r += 1);
        Some(fork_state)
    }

    /// The saved state and its text, read at one instant.
    pub fn snapshot(&self) -> (Vec<u8>, String) {
        let inner = self.lock();
        let txn = inner.doc.transact();
        (
            txn.encode_state_as_update_v1(&StateVector::default()),
            inner.text.get_string(&txn),
        )
    }

    /// This side's state vector, encoded.
    pub fn state_vector(&self) -> Vec<u8> {
        self.lock().doc.transact().state_vector().encode_v1()
    }

    /// Apply an update; `Ok(false)` when it changed nothing.
    fn apply(inner: &mut Inner, bytes: &[u8]) -> Result<bool, Refused> {
        let update = Update::decode_v1(bytes).map_err(|_| Refused::Malformed)?;
        if update.is_empty() {
            return Ok(false);
        }
        let before = inner.doc.transact().state_vector();
        let len = inner.text.get_string(&inner.doc.transact()).len();
        Limit::growth(len, bytes.len())?;
        let mut txn = inner.doc.transact_mut();
        txn.apply_update(update).map_err(|_| Refused::Malformed)?;
        drop(txn);
        Ok(inner.doc.transact().state_vector() != before)
    }

    fn send(inner: &mut Inner, peer: PeerId, msg: Vec<u8>) {
        let full = match inner.peers.get(&peer) {
            Some(p) => p.tx.try_send(msg).is_err(),
            None => false,
        };
        if full {
            inner.peers.remove(&peer);
        }
    }

    fn broadcast(inner: &mut Inner, except: Option<PeerId>, msg: &[u8]) {
        let mut dead = Vec::new();
        for (id, p) in &inner.peers {
            if Some(*id) != except && p.tx.try_send(msg.to_vec()).is_err() {
                dead.push(*id);
            }
        }
        for id in dead {
            inner.peers.remove(&id);
        }
    }
}

/// Every message in a frame, or `None` if any of it fails to decode.
fn decode_all(frame: &[u8]) -> Option<Vec<Message>> {
    let mut decoder = DecoderV1::new(Cursor::new(frame));
    let out = MessageReader::new(&mut decoder)
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    if out.is_empty() {
        return None;
    }
    Some(out)
}

#[cfg(test)]
pub(crate) mod tests;
