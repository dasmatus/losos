//! Keeping three managers. A box joins as a worker once three managers are
//! counted, so when one of the three goes for good, or was only ever half
//! joined, nothing else would bring the number back up and the Swarm would
//! stop at the next box that goes away.

use super::{Daemon, NodeWish, Offer};
use anyhow::Context as _;
use serde_json::{json, Value};

/// One node as the count of managers sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Voter {
    pub(super) id: String,
    hostname: String,
    /// In Raft, up or not, or on its way in after a promotion.
    counts: bool,
    /// Up, and free to take work.
    fit: bool,
    /// The one manager Raft follows.
    leads: bool,
}

impl Voter {
    /// Read a node out of `/nodes`. A manager that is down still counts: it
    /// is in Raft until it is removed, and a box that only reboots comes
    /// back. One that is down and never got into Raft does not.
    pub(super) fn read(node: &Value) -> Self {
        let ready = node["Status"]["State"] == "ready";
        let text = |value: &Value| value.as_str().unwrap_or_default().to_owned();
        Self {
            id: text(&node["ID"]),
            hostname: text(&node["Description"]["Hostname"]),
            counts: node["ManagerStatus"].is_object()
                || (ready && node["Spec"]["Role"] == "manager"),
            fit: ready && node["Spec"]["Availability"] == "active",
            leads: node["ManagerStatus"]["Leader"] == true,
        }
    }

    /// The workers to promote, lowest-named first. Only a node named by a
    /// box's signed offer is picked: a manager holds the Swarm's secrets and
    /// its join tokens.
    pub(super) fn to_promote(nodes: &[Self], wishes: &[NodeWish]) -> Vec<Self> {
        let managers = nodes.iter().filter(|node| node.counts).count();
        let offered = |node: &&Self| {
            wishes
                .iter()
                .any(|wish| wish.node == node.id && wish.availability == "active")
        };
        let mut spare: Vec<Self> = nodes
            .iter()
            .filter(|node| !node.counts && node.fit)
            .filter(offered)
            .cloned()
            .collect();
        spare.sort_by(|left, right| (&left.hostname, &left.id).cmp(&(&right.hostname, &right.id)));
        spare.truncate(Offer::managers_wanted().saturating_sub(managers));
        spare
    }
}

impl Daemon {
    /// Promote workers until the Swarm has the managers it wants, when `own`
    /// is its leader: two managers could each fill the one vacancy.
    ///
    /// # Errors
    /// The socket refuses, or the engine refuses a promotion.
    pub fn keep_managers(&self, own: Option<&str>, wishes: &[NodeWish]) -> anyhow::Result<()> {
        let answer = self.expect_ok("GET", "/nodes", None)?;
        let nodes: Vec<Voter> = answer
            .as_array()
            .into_iter()
            .flatten()
            .map(Voter::read)
            .collect();
        if !nodes
            .iter()
            .any(|node| node.leads && own == Some(node.id.as_str()))
        {
            return Ok(());
        }
        for worker in Voter::to_promote(&nodes, wishes) {
            let path = format!("/nodes/{}", worker.id);
            let current = self.expect_ok("GET", &path, None)?;
            // Paused, drained or gone since the list was read.
            if !Voter::read(&current).fit {
                continue;
            }
            let version = current["Version"]["Index"]
                .as_u64()
                .context("the node has no version")?;
            let mut spec = current["Spec"].clone();
            spec["Role"] = json!("manager");
            let update = format!("{path}/update?version={version}");
            self.expect_ok("POST", &update, Some(&spec))?;
            tracing::info!("swarm: promoted {} to a manager", worker.hostname);
        }
        Ok(())
    }
}
