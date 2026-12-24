//! A box whose join failed half way, or that came back under a new node
//! id, leaves a dead entry under its own name beside its living one.
//! Managers clear such entries, so a ghost manager never counts against
//! Raft's quorum.

use super::{Daemon, Engine, SwarmNode};
use anyhow::Context as _;
use serde_json::{json, Value};

impl SwarmNode {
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
}

impl Daemon {
    /// Remove every ghost entry; only a manager can.
    ///
    /// # Errors
    /// The engine refuses a demotion or a removal.
    pub fn prune_ghosts(&self) -> anyhow::Result<()> {
        for ghost in SwarmNode::ghosts(&self.swarm_nodes()?) {
            self.remove_node(&ghost)?;
            tracing::info!("swarm: cleared a dead entry of {}", ghost.hostname);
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
