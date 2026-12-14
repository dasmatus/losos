//! The running service: answer links from paired boxes on the socket
//! nginx forwards `/hivemind/v1/link` to, and apply what they send.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use losos_hivemind::hybrid::{SignPublic, Signer};
use tokio::net::{UnixListener, UnixStream};

use crate::index::Index;
use crate::link::{Me, Session};
use crate::public::PublicBytes;
use crate::serve::Boxes;

/// What every link of this box shares.
pub struct Service {
    pub name: String,
    pub signer: Signer,
    pub index: Index,
    pub objects: PathBuf,
}

impl Service {
    /// Answer links on `listener` until the process ends.
    pub async fn run(self: Arc<Self>, listener: UnixListener) {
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
            .filter_map(|(name, bytes)| PublicBytes::decode(&bytes).ok().map(|k| (name, k)))
            .collect()
    }

    async fn one_link(&self, stream: UnixStream) {
        let Ok(ws) = tokio_tungstenite::accept_async(stream).await else {
            return;
        };
        let pinned = self.pinned().await;
        let mut nonce = [0u8; 32];
        if aws_lc_rs::rand::fill(&mut nonce).is_err() {
            return;
        }
        let me = Me {
            name: &self.name,
            signer: &self.signer,
        };
        let Ok(mut session) = Session::answer(ws, &me, |n| pinned.get(n).cloned(), nonce).await
        else {
            eprintln!("<4>hivemind: a link was refused at its handshake");
            return;
        };
        let boxes = Boxes {
            root: self.objects.clone(),
            index: &self.index,
        };
        while let Ok(frame) = session.recv().await {
            let replies = match boxes.handle(&session.peer, frame).await {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("<3>hivemind: {}: {e}", session.peer);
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
