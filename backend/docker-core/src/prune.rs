//! A box whose join failed half way, or that came back under a new node
//! id, leaves a dead entry under its own name beside its living one.
//! Managers clear such entries, so a ghost manager never counts against
//! Raft's quorum. A join refused before the box ever described itself
//! leaves an entry with no name at all, and those go too.

use crate::SwarmNode;
use alloc::vec::Vec;
use chrono::{DateTime, TimeDelta, Utc};
use losos_states::State;
use serde_json::Value;

impl SwarmNode {
    /// The down nodes whose box also has a ready node in the Swarm.
    #[must_use]
    pub fn ghosts(nodes: &[SwarmNode]) -> Vec<SwarmNode> {
        nodes
            .iter()
            .filter(|node| {
                *node.status() == State::Down
                    && nodes.iter().any(|other| {
                        *other.hostname() == *node.hostname() && *other.status() == State::Ready
                    })
            })
            .cloned()
            .collect()
    }

    /// The entries of joins that were refused: Docker made the node, and no
    /// box ever connected under it. One younger than five minutes may still
    /// be a box on its way in.
    #[must_use]
    pub fn refused_joins(answer: &Value, now: DateTime<Utc>) -> Vec<Self> {
        let nodes = answer.as_array().into_iter().flatten();
        nodes
            .filter(|node| {
                let created = node["CreatedAt"].as_str().unwrap_or_default();
                let old = DateTime::parse_from_rfc3339(created)
                    .is_ok_and(|at| now.signed_duration_since(at) > TimeDelta::minutes(5));
                old && !node["ManagerStatus"].is_object()
            })
            .map(Self::of)
            .filter(|node| node.hostname().is_empty() && *node.status() == State::Unknown)
            .collect()
    }
}
