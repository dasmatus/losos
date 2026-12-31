//! The running service: links and pairing from other boxes on its LAN
//! port (`/link`, and `/pair` only while a code is showing), and
//! lososd's requests on the control socket ([`crate::control`]).

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use losos_hivemind::hybrid::{SignPublic, Signer};
use losos_hivemind_server_core::writer::WriterId;
use losos_volumes::shelf::Shelf;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::TcpListener;
use tokio_tungstenite::tungstenite::handshake::server::{Request, Response};
use tokio_tungstenite::WebSocketStream;

use crate::index::Index;
use crate::link::{Me, Session};
use crate::pair_link::{Card, Pairing};
use crate::pool::Path;
use crate::public::PublicBytes;
use crate::serve::Boxes;
use crate::words::Words;

/// How long an incoming connection may take before it is dropped.
#[derive(Debug, Clone, Copy)]
enum Wait {
    /// The WebSocket upgrade, and then the link's handshake.
    Handshake,
}

impl Wait {
    fn duration(self) -> Duration {
        match self {
            Self::Handshake => Duration::from_secs(20),
        }
    }
}

/// What every link and request of this box shares.
#[derive(losos_fields::Fields)]
#[fields(get, build)]
pub struct Service {
    name: String,
    /// Where other boxes reach this one's links, such as `ws://a.local:2334`.
    url: String,
    signer: Signer,
    index: Index,
    objects: PathBuf,
    /// This box's id in version vectors.
    me: u64,
    pairing: Pairing,
    /// Whether this box shares its storage ([`Boxes::standby`]).
    standby: bool,
    /// Whether it also keeps copies for the boxes an edge gateway listed,
    /// and they for it ([`crate::pool`]).
    pooled: bool,
    /// The volume copies this box holds, where it is in the mesh's Swarm.
    shelf: Option<Arc<Shelf>>,
    /// What lososd has this box say to the paired ones.
    words: Words,
}

impl Service {
    /// This box's id in version vectors, from its signing key: two boxes
    /// that share a host name still write under different ids.
    #[must_use]
    pub fn writer_id(public: &SignPublic) -> u64 {
        WriterId::of(public)
    }

    /// Answer other boxes on `listener` until the process ends.
    pub async fn run(self: Arc<Self>, listener: TcpListener) {
        loop {
            match listener.accept().await {
                Ok((stream, _)) => {
                    let me = self.clone();
                    tokio::spawn(async move { me.one_link(stream).await });
                }
                Err(e) => eprintln!("<4>hivemind: accept failed: {e}"),
            }
        }
    }

    async fn pinned(&self, path: Path) -> HashMap<String, SignPublic> {
        let peers = self.reached(path).await.unwrap_or_default();
        peers
            .into_iter()
            .filter_map(|p| {
                PublicBytes::decode(p.public())
                    .ok()
                    .map(|k| (p.name().clone(), k))
            })
            .collect()
    }

    async fn one_link<S: AsyncRead + AsyncWrite + Unpin>(&self, stream: S) {
        let mut path = String::new();
        let read_path = |req: &Request, resp: Response| {
            path = req.uri().path().to_string();
            Ok(resp)
        };
        let accept = tokio_tungstenite::accept_hdr_async(stream, read_path);
        let Ok(Ok(ws)) = tokio::time::timeout(Wait::Handshake.duration(), accept).await else {
            return;
        };
        match path.as_str() {
            "/link" => self.answer_link(ws).await,
            "/volume" => self.answer_volumes(ws).await,
            "/pair" if self.pairing.open().await => self.answer_pair(ws).await,
            _ => {}
        }
    }

    async fn answer_pair<S: AsyncRead + AsyncWrite + Unpin>(&self, ws: WebSocketStream<S>) {
        let public = self.signer.public();
        let card = Card::build()
            .name(&self.name)
            .url(&self.url)
            .public(&public)
            .done();
        match self.pairing.answer(ws, &card).await {
            Ok(peer) => match self.index.pair(&peer).await {
                Ok(()) => eprintln!("<5>hivemind: paired with {}", peer.name()),
                Err(e) => eprintln!("<3>hivemind: {} could not be pinned: {e:?}", peer.name()),
            },
            Err(e) => eprintln!("<4>hivemind: a pairing was refused: {e:?}"),
        }
    }

    /// The handshake of a link another box opened, `None` when refused.
    pub(crate) async fn greet<S: AsyncRead + AsyncWrite + Unpin>(
        &self,
        ws: WebSocketStream<S>,
        path: Path,
    ) -> Option<Session<S>> {
        let pinned = self.pinned(path).await;
        let me = Me::new(&self.name, &self.signer);
        let answer = Session::answer(ws, &me, |n| pinned.get(n).cloned());
        let greeted = tokio::time::timeout(Wait::Handshake.duration(), answer).await;
        let session = greeted.ok().and_then(Result::ok);
        if session.is_none() {
            eprintln!("<4>hivemind: a link was refused at its handshake");
        }
        session
    }

    async fn answer_link<S: AsyncRead + AsyncWrite + Unpin>(&self, ws: WebSocketStream<S>) {
        let Some(mut session) = self.greet(ws, Path::Link).await else {
            return;
        };
        let boxes = Boxes::build()
            .root(self.objects.clone())
            .index(&self.index)
            .standby(self.standby)
            .words(&self.words)
            .done();
        while let Ok(frame) = session.recv().await {
            let replies = match boxes.handle(session.peer(), frame).await {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("<3>hivemind: {}: {e:?}", session.peer());
                    break;
                }
            };
            for reply in replies {
                if session.send(&reply).await.is_err() {
                    return;
                }
            }
        }
    }
}
