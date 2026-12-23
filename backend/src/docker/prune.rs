//! A box whose join failed half way, or that came back under a new node
//! id, leaves a dead entry under its own name beside its living one.
//! Managers clear such entries, so a ghost manager never counts against
//! Raft's quorum. A join refused before the box ever described itself
//! leaves an entry with no name at all, and those go too.

use super::{Daemon, SwarmNode};
use anyhow::Context as _;
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::{json, Value};

impl SwarmNode {
    /// Every node in a `/nodes` answer.
    pub(super) fn all_of(answer: &Value) -> Vec<Self> {
        let nodes = answer.as_array().into_iter().flatten();
        nodes.map(Self::of).collect()
    }

    fn of(node: &Value) -> Self {
        Self {
            id: Daemon::text(&node["ID"]),
            hostname: Daemon::text(&node["Description"]["Hostname"]),
            role: Self::role_of(node),
            status: Daemon::text(&node["Status"]["State"]),
            availability: Daemon::text(&node["Spec"]["Availability"]),
            addr: Daemon::text(&node["Status"]["Addr"]),
        }
    }

    /// A node's role as the Swarm lives it. A box whose join failed half way
    /// says `manager` in its spec for good, but Raft never took it in: it
    /// counts towards no quorum, and Docker refuses to demote it.
    pub(super) fn role_of(node: &Value) -> String {
        let role = if node["ManagerStatus"].is_object() {
            "manager"
        } else {
            "worker"
        };
        role.to_owned()
    }

    /// The down nodes whose box also has a ready node in the Swarm.
    #[must_use]
    pub fn ghosts(nodes: &[SwarmNode]) -> Vec<SwarmNode> {
        nodes
            .iter()
            .filter(|node| {
                node.status == "down"
                    && nodes
                        .iter()
                        .any(|other| other.hostname == node.hostname && other.status == "ready")
            })
            .cloned()
            .collect()
    }

    /// The entries of joins that were refused: Docker made the node, and no
    /// box ever connected under it. One younger than five minutes may still
    /// be a box on its way in.
    pub(super) fn refused_joins(answer: &Value, now: DateTime<Utc>) -> Vec<Self> {
        let nodes = answer.as_array().into_iter().flatten();
        nodes
            .filter(|node| {
                let created = node["CreatedAt"].as_str().unwrap_or_default();
                let old = DateTime::parse_from_rfc3339(created)
                    .is_ok_and(|at| now.signed_duration_since(at) > TimeDelta::minutes(5));
                old && !node["ManagerStatus"].is_object()
            })
            .map(Self::of)
            .filter(|node| node.hostname.is_empty() && node.status == "unknown")
            .collect()
    }
}

impl Daemon {
    /// Remove every ghost entry and every refused join; only a manager can.
    ///
    /// # Errors
    /// The engine refuses a demotion or a removal.
    pub fn prune_ghosts(&self) -> anyhow::Result<()> {
        let answer = self.expect_ok("GET", "/nodes", None)?;
        for ghost in SwarmNode::ghosts(&SwarmNode::all_of(&answer)) {
            self.remove_node(&ghost)?;
            tracing::info!("swarm: cleared a dead entry of {}", ghost.hostname);
        }
        for refused in SwarmNode::refused_joins(&answer, Utc::now()) {
            self.remove_node(&refused)?;
            tracing::info!("swarm: cleared the entry of a refused join");
        }
        Ok(())
    }

    /// Demote `node` when it is a manager, then remove it.
    fn remove_node(&self, node: &SwarmNode) -> anyhow::Result<()> {
        let path = format!("/nodes/{}", node.id);
        if node.role == "manager" {
            let current = self.expect_ok("GET", &path, None)?;
            let version = current["Version"]["Index"]
                .as_u64()
                .context("the node has no version")?;
            let mut spec = current["Spec"].clone();
            spec["Role"] = json!("worker");
            let update = format!("{path}/update?version={version}");
            self.expect_ok("POST", &update, Some(&spec))?;
        }
        self.expect_ok("DELETE", &format!("{path}?force=true"), None)?;
        Ok(())
    }
}
