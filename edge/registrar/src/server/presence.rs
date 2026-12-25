//! Which sellers are online, for the slots their buyers paid for.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use super::AppState;
use crate::engine::{Nodes as _, Socket};
use crate::machines::Hosts;
use crate::window::ComputeWindow;

/// The Swarm's nodes, and which enrolled box each one is.
struct Mesh {
    nodes: Vec<Value>,
    windows: BTreeMap<String, ComputeWindow>,
}

impl Mesh {
    /// Whether `seller`'s box is up in the mesh; `None` when it has no node
    /// there that is known to be its own.
    fn has_up(&self, seller: &str) -> Option<bool> {
        let hosts = Hosts::new(&self.windows);
        let mut own = self.nodes.iter();
        let node = own.find(|node| hosts.owner(node) == Some(seller))?;
        Some(node["Status"]["State"] == "ready")
    }
}

impl AppState {
    /// Which of `watched` are online, and whether this pass could tell. A box
    /// is online while its node is up in the mesh, which serves what it sold;
    /// one the mesh does not know, while its heartbeats come. A pass that
    /// could not look counts no offline time (`crate::slots::observe`).
    pub(super) async fn seller_presence(
        &self,
        watched: &BTreeSet<String>,
    ) -> (BTreeSet<String>, bool) {
        if watched.is_empty() {
            return (BTreeSet::new(), true);
        }
        let ttl = self.opts.heartbeat_ttl();
        // A heartbeat the edge itself turned away proves nothing.
        let shedding = self
            .last_shed
            .lock()
            .map_or(true, |last| last.is_some_and(|when| when.elapsed() < ttl));
        let heard = self.reg.alive(ttl).await;
        let mesh = self.mesh().await;
        let mut can_tell = !shedding;
        let mut online = BTreeSet::new();
        for seller in watched {
            let known = mesh.as_ref().and_then(|mesh| mesh.has_up(seller));
            if known.unwrap_or_else(|| heard.contains(seller)) {
                online.insert(seller.clone());
            } else if mesh.is_none() && self.opts.engine_socket().is_some() {
                // Neither the mesh nor the box answered: the edge cannot tell
                // which side is down.
                can_tell = false;
            }
        }
        (online, can_tell)
    }

    async fn mesh(&self) -> Option<Mesh> {
        let engine = Socket::at(self.opts.engine_socket().as_deref()?).ok()?;
        Some(Mesh {
            nodes: engine.nodes().await.ok()?,
            windows: self.reg.compute_windows().await,
        })
    }
}
