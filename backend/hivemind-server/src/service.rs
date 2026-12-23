//! The running service: links and pairing from other boxes on its LAN
//! port (`/link`, and `/pair` only while a code is showing), and
//! lososd's requests on the control socket ([`crate::control`]).

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use losos_hivemind::hybrid::{SignPublic, Signer};
use losos_volumes::shelf::Shelf;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::TcpListener;
use tokio_tungstenite::tungstenite::handshake::server::{Request, Response};
use tokio_tungstenite::WebSocketStream;

use crate::index::Index;
use crate::link::{Me, Session};
use crate::pair_link::{Card, Pairing};
use crate::public::PublicBytes;
use crate::serve::Boxes;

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
pub struct Service {
    pub name: String,
    /// Where other boxes reach this one's links, such as `ws://a.local:2334`.
    pub url: String,
    pub signer: Signer,
    pub index: Index,
    pub objects: PathBuf,
    /// This box's id in version vectors.
    pub me: u64,
    pub pairing: Pairing,
    /// Whether this box shares its storage ([`Boxes::standby`]).
    pub standby: bool,
    /// The volume copies this box holds, where it is in the mesh's Swarm.
    pub shelf: Option<Arc<Shelf>>,
}

impl Service {
    /// This box's id in version vectors, from its signing key: two boxes
    /// that share a host name still write under different ids.
    #[must_use]
    pub fn writer_id(public: &SignPublic) -> u64 {
        let mut key = public.ecdsa.clone();
        key.extend_from_slice(&public.mldsa);
        let hash = blake3::derive_key("losos hivemind 2026-12 writer id", &key);
        let mut first = [0u8; 8];
        first.copy_from_slice(&hash[..8]);
        u64::from_le_bytes(first)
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

    async fn pinned(&self) -> HashMap<String, SignPublic> {
        let peers = self.index.peers().await.unwrap_or_default();
        peers
            .into_iter()
            .filter_map(|p| PublicBytes::decode(&p.public).ok().map(|k| (p.name, k)))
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
        let card = Card {
            name: &self.name,
            url: &self.url,
            public: &public,
        };
        match self.pairing.answer(ws, &card).await {
            Ok(peer) => match self.index.pair(&peer).await {
                Ok(()) => eprintln!("<5>hivemind: paired with {}", peer.name),
                Err(e) => eprintln!("<3>hivemind: {} could not be pinned: {e:?}", peer.name),
            },
            Err(e) => eprintln!("<4>hivemind: a pairing was refused: {e:?}"),
        }
    }

    /// The handshake of a link another box opened, `None` when refused.
    pub(crate) async fn greet<S: AsyncRead + AsyncWrite + Unpin>(
        &self,
        ws: WebSocketStream<S>,
    ) -> Option<Session<S>> {
        let pinned = self.pinned().await;
        let me = Me {
            name: &self.name,
            signer: &self.signer,
        };
        let answer = Session::answer(ws, &me, |n| pinned.get(n).cloned());
        let greeted = tokio::time::timeout(Wait::Handshake.duration(), answer).await;
        let session = greeted.ok().and_then(Result::ok);
        if session.is_none() {
            eprintln!("<4>hivemind: a link was refused at its handshake");
        }
        session
    }

    async fn answer_link<S: AsyncRead + AsyncWrite + Unpin>(&self, ws: WebSocketStream<S>) {
        let Some(mut session) = self.greet(ws).await else {
            return;
        };
        let boxes = Boxes {
            root: self.objects.clone(),
            index: &self.index,
            standby: self.standby,
        };
        while let Ok(frame) = session.recv().await {
            let replies = match boxes.handle(&session.peer, frame).await {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("<3>hivemind: {}: {e:?}", session.peer);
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
