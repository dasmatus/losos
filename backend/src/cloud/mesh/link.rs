//! One connection between two boxes, and the handshake that opens it.
//!
//! A link is a WebSocket at `/mesh/v1/link`, dialled by whichever box has
//! something to say. Both sides then use it the same way: JSON requests
//! with an id and their answers in text frames, and the y-sync messages of
//! every document the two share in binary frames, each with the document's
//! name in front. A box keeps one link per other box.
//!
//! The handshake, in text frames, before anything else is read:
//!
//! ```text
//!   dialler  -> hello   { v: 1, from, to, key, nonce: cn }
//!   answerer -> welcome { from: to, key, nonce: sn, sig: S("server", cn, sn, from, to) }
//!   dialler  -> auth    { sig: S("client", cn, sn, from, to) }
//!   answerer -> ready
//! ```
//!
//! Each side signs both nonces and both names with its box key, so neither
//! signature can be replayed on another connection or toward another box.
//! The dialler checks the answer against the key it pinned for the name it
//! dialled (pinning it on first contact). The answerer has only the
//! dialler's word for its name, so the first time it hears from a box it
//! dials that name itself and takes the key it finds there; a box that
//! claims another box's name fails that check.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

pub use losos_cloud_core::mesh::Frame;
use losos_cloud_core::mesh::{DocFrame, Early, Handshake, Hello, Packet, Proof, Refusal};
use serde_json::Value;
use tokio::sync::{mpsc, oneshot, watch};

use super::db::Pin;
use super::identity;
use super::{Mesh, MeshError, Op};
use crate::cloud::collab::hub::Doc;
use crate::cloud::collab::room::{Access, PeerId};

/// The two ends of a connection, whatever carries it.
pub type Wire = (mpsc::Sender<Frame>, mpsc::Receiver<Frame>);

/// How long a handshake step or a request may take.
pub const STEP: Duration = Duration::from_secs(15);

/// How often each side says it is still there, and how long a silent link
/// stays open. A connection whose other end vanished (a cable pulled, a
/// box asleep) never closes on its own: TCP would keep it for many minutes.
pub const BEAT: Duration = Duration::from_secs(10);
pub const SILENCE: Duration = Duration::from_secs(30);

async fn send(tx: &mpsc::Sender<Frame>, h: &Handshake) -> Result<(), MeshError> {
    tx.send(h.frame()?).await.map_err(|_| MeshError::Closed)
}

async fn recv(rx: &mut mpsc::Receiver<Frame>) -> Result<Handshake, MeshError> {
    match tokio::time::timeout(STEP, rx.recv()).await {
        Err(_) => Err(MeshError::Timeout),
        Ok(None) => Err(MeshError::Closed),
        Ok(Some(frame)) => Handshake::read(&frame),
    }
}

/// Tell the dialler why not, and hand back the error.
async fn refuse(tx: &mpsc::Sender<Frame>, refusal: Refusal) -> MeshError {
    let reason = refusal.reason.into();
    let _ = send(tx, &Handshake::Refused { reason }).await;
    refusal.error
}

/// The dialler's side. `to` is the name that was dialled.
pub(crate) async fn client_handshake(
    mesh: &Mesh,
    to: &str,
    wire: &mut Wire,
) -> Result<(), MeshError> {
    let (tx, rx) = wire;
    let nonce = identity::nonce();
    let hello = Handshake::Hello {
        version: 1,
        from: mesh.name.clone(),
        to: to.into(),
        key: mesh.identity.public(),
        nonce: nonce.clone(),
    };
    send(tx, &hello).await?;
    let welcome = recv(rx).await?.into_welcome(to)?;
    let proof = Proof {
        client_nonce: &nonce,
        server_nonce: &welcome.nonce,
        client: &mesh.name,
        server: to,
    };
    if !identity::verify(&welcome.key, &proof.by_server(), &welcome.signature) {
        return Err(MeshError::BadSignature);
    }
    match mesh
        .db
        .pin(to, &welcome.key)
        .map_err(|_| MeshError::Store)?
    {
        Pin::New | Pin::Same => {}
        Pin::Changed(_) => return Err(MeshError::KeyChanged(to.into())),
    }
    let sig = mesh.identity.sign(&proof.by_client());
    send(tx, &Handshake::Auth { sig }).await?;
    recv(rx).await?.into_ready()
}

/// The answerer's side; the dialler's box name once it checks out.
pub(crate) async fn server_handshake(
    mesh: &Arc<Mesh>,
    wire: &mut Wire,
) -> Result<String, MeshError> {
    let (tx, rx) = wire;
    let Hello { from, key, nonce } = match recv(rx).await?.into_hello(&mesh.name) {
        Ok(hello) => hello,
        Err(refusal) => return Err(refuse(tx, refusal).await),
    };
    let mine = identity::nonce();
    let proof = Proof {
        client_nonce: &nonce,
        server_nonce: &mine,
        client: &from,
        server: &mesh.name,
    };
    let welcome = Handshake::Welcome {
        from: mesh.name.clone(),
        key: mesh.identity.public(),
        nonce: mine.clone(),
        sig: mesh.identity.sign(&proof.by_server()),
    };
    send(tx, &welcome).await?;
    match recv(rx).await?.into_auth() {
        Ok(sig) if identity::verify(&key, &proof.by_client(), &sig) => {}
        Ok(_) => return Err(refuse(tx, Refusal::bad_signature()).await),
        Err(refusal) => return Err(refuse(tx, refusal).await),
    }
    let checked = match Refusal::check_pin(mesh.db.pinned(&from).as_deref(), &from, &key) {
        // Never met: ask the box at that name for its key.
        Ok(false) => Refusal::check_learned(mesh.learn_key(&from).await, &key),
        Ok(true) => Ok(()),
        Err(refusal) => Err(refusal),
    };
    if let Err(refusal) = checked {
        return Err(refuse(tx, refusal).await);
    }
    send(tx, &Handshake::Ready).await?;
    Ok(from)
}

struct Attached {
    doc: Arc<Doc>,
    peer: PeerId,
    access: Access,
    task: tokio::task::AbortHandle,
}

/// An open link to another box.
pub struct Link {
    /// The other box's name, checked by the handshake.
    pub peer: String,
    out: mpsc::Sender<Frame>,
    pending: Mutex<HashMap<u64, oneshot::Sender<Result<Value, String>>>>,
    next: AtomicU64,
    docs: Mutex<HashMap<String, Attached>>,
    /// Frames for documents this side asked to open and has not attached
    /// yet, by name.
    early: Mutex<Early>,
    closed: watch::Sender<bool>,
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Link {
    /// A link over an open, handshaken wire. Its reader runs until the
    /// wire closes.
    pub fn start(mesh: &Arc<Mesh>, peer: String, wire: Wire) -> Arc<Link> {
        let (out, rx) = wire;
        let (closed, _) = watch::channel(false);
        let link = Arc::new(Link {
            peer,
            out,
            pending: Mutex::new(HashMap::new()),
            next: AtomicU64::new(1),
            docs: Mutex::new(HashMap::new()),
            early: Mutex::new(Early::default()),
            closed,
        });
        tokio::spawn(link.clone().read(Arc::downgrade(mesh), rx));
        tokio::spawn(link.clone().beat());
        link
    }

    async fn beat(self: Arc<Self>) {
        let Ok(beat) = Packet::Beat.frame() else {
            return;
        };
        let mut closed = self.closed.subscribe();
        loop {
            tokio::select! {
                () = tokio::time::sleep(BEAT) => {}
                _ = closed.changed() => return,
            }
            if self.is_closed() || self.out.send(beat.clone()).await.is_err() {
                return;
            }
        }
    }

    pub fn is_closed(&self) -> bool {
        *self.closed.borrow() || self.out.is_closed()
    }

    /// Wait until the link closes.
    pub async fn wait_closed(&self) {
        let mut rx = self.closed.subscribe();
        while !*rx.borrow_and_update() {
            if rx.changed().await.is_err() {
                return;
            }
        }
    }

    /// Ask the other box something and wait for its answer.
    pub(crate) async fn request(&self, op: Op) -> Result<Value, MeshError> {
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        let (tx, rx) = oneshot::channel();
        lock(&self.pending).insert(id, tx);
        let frame = Packet::Req { id, op }.frame()?;
        if self.out.send(frame).await.is_err() {
            lock(&self.pending).remove(&id);
            return Err(MeshError::Closed);
        }
        match tokio::time::timeout(STEP, rx).await {
            Err(_) => {
                lock(&self.pending).remove(&id);
                Err(MeshError::Timeout)
            }
            Ok(Err(_)) => Err(MeshError::Closed),
            Ok(Ok(Ok(v))) => Ok(v),
            Ok(Ok(Err(e))) => Err(MeshError::Remote(e)),
        }
    }

    /// Hold frames for `name` until it is attached: this side asked the
    /// other to open it.
    pub fn expect(&self, name: &str) {
        lock(&self.early).expect(name);
    }

    /// Stop holding frames for `name`.
    pub fn unexpect(&self, name: &str) {
        lock(&self.early).take(name);
    }

    /// Carry a document over this link: the room's messages go out under
    /// `name`, and what arrives under `name` goes into the room as a peer
    /// with `access`.
    pub fn attach(self: &Arc<Self>, name: &str, doc: Arc<Doc>, access: Access) {
        let mut docs = lock(&self.docs);
        if docs.contains_key(name) {
            return;
        }
        let (peer, rx) = doc.room.join(access);
        for frame in lock(&self.early).take(name) {
            let _ = doc.room.receive(peer, &frame);
        }
        let task = tokio::spawn(self.clone().forward(name.to_string(), rx)).abort_handle();
        docs.insert(
            name.to_string(),
            Attached {
                doc,
                peer,
                access,
                task,
            },
        );
    }

    /// Whether a document is carried.
    pub fn carries(&self, name: &str) -> bool {
        lock(&self.docs).contains_key(name)
    }

    /// Change what the other box may do in a document it has open.
    pub fn set_access(&self, name: &str, access: Access) {
        if let Some(a) = lock(&self.docs).get_mut(name) {
            a.access = access;
            a.doc.room.set_access(a.peer, access);
        }
    }

    /// Stop carrying a document.
    pub fn detach(&self, name: &str) {
        if let Some(a) = lock(&self.docs).remove(name) {
            a.task.abort();
            a.doc.room.leave(a.peer);
        }
    }

    /// Every document whose name starts with `share/`.
    pub fn detach_share(&self, share: &str) {
        let names: Vec<String> = lock(&self.docs)
            .keys()
            .filter(|k| DocFrame::is_of(k, share))
            .cloned()
            .collect();
        for n in names {
            self.detach(&n);
        }
    }

    async fn forward(self: Arc<Self>, name: String, mut rx: mpsc::Receiver<Vec<u8>>) {
        loop {
            while let Some(m) = rx.recv().await {
                let message = DocFrame {
                    name: &name,
                    payload: &m,
                };
                let frame = Frame::Binary(message.encode());
                if self.out.send(frame).await.is_err() {
                    return;
                }
            }
            // The room dropped this peer (its queue filled). Join again; the
            // fresh sync step brings the other side back up to date.
            let mut docs = lock(&self.docs);
            let Some(a) = docs.get_mut(&name) else { return };
            if self.is_closed() {
                return;
            }
            let (peer, next) = a.doc.room.join(a.access);
            a.peer = peer;
            rx = next;
        }
    }

    async fn read(self: Arc<Self>, mesh: std::sync::Weak<Mesh>, mut rx: mpsc::Receiver<Frame>) {
        loop {
            let frame = match tokio::time::timeout(SILENCE, rx.recv()).await {
                Ok(Some(frame)) => frame,
                Ok(None) => break,
                Err(_) => {
                    tracing::info!(peer = %self.peer, "mesh: the other box went silent");
                    break;
                }
            };
            match frame {
                Frame::Binary(b) => {
                    let Some(message) = DocFrame::decode(&b) else {
                        continue;
                    };
                    let name = message.name;
                    let target = lock(&self.docs).get(name).map(|a| (a.doc.clone(), a.peer));
                    if let Some((doc, peer)) = target {
                        if let Err(e) = doc.room.receive(peer, message.payload) {
                            tracing::warn!(peer = %self.peer, doc = name, error = %e, "mesh: refused a document message");
                        }
                    } else {
                        lock(&self.early).hold(message);
                    }
                }
                Frame::Text(t) => match Packet::read(&t) {
                    Some(Packet::Res { id, ok, err }) => {
                        if let Some(tx) = lock(&self.pending).remove(&id) {
                            let _ = tx.send(Packet::outcome(ok, err));
                        }
                    }
                    Some(Packet::Beat) => {}
                    Some(Packet::Req { id, op }) => {
                        let Some(mesh) = mesh.upgrade() else { break };
                        let link = self.clone();
                        tokio::spawn(async move {
                            let answer = Packet::answer(id, mesh.handle(&link, op).await);
                            if let Ok(frame) = answer.frame() {
                                let _ = link.out.send(frame).await;
                            }
                        });
                    }
                    None => {
                        tracing::warn!(peer = %self.peer, "mesh: a frame that does not parse");
                    }
                },
            }
        }
        self.close();
        if let Some(mesh) = mesh.upgrade() {
            mesh.forget_link(&self);
        }
    }

    /// Leave every room and fail every waiting request.
    pub fn close(&self) {
        self.closed.send_replace(true);
        let names: Vec<String> = lock(&self.docs).keys().cloned().collect();
        for n in names {
            self.detach(&n);
        }
        lock(&self.pending).clear();
        lock(&self.early).clear();
    }
}
