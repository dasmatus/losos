//! Keeping three managers. A box joins as a worker once three managers are
//! counted, so when one of the three goes for good, or was only ever half
//! joined, nothing else would bring the number back up and the Swarm would
//! stop at the next box that goes away.

use crate::{NodeWish, Offer};
use alloc::borrow::ToOwned as _;
use alloc::string::String;
use alloc::vec::Vec;
use serde_json::Value;

/// One node as the count of managers sees it.
#[derive(Clone, Debug, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(id, hostname, fit))]
pub struct Voter {
    id: String,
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
    #[must_use]
    pub fn read(node: &Value) -> Self {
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

    /// Every node in a `/nodes` answer.
    #[must_use]
    pub fn all_of(answer: &Value) -> Vec<Self> {
        let nodes = answer.as_array().into_iter().flatten();
        nodes.map(Self::read).collect()
    }

    /// Whether `own` is the manager Raft follows. Only that one promotes:
    /// two managers could each fill the one vacancy.
    #[must_use]
    pub fn is_led_by(nodes: &[Self], own: Option<&str>) -> bool {
        nodes
            .iter()
            .any(|node| node.leads && own == Some(node.id.as_str()))
    }

    /// The workers to promote, lowest-named first. Only a node named by a
    /// box's signed offer is picked: a manager holds the Swarm's secrets and
    /// its join tokens.
    #[must_use]
    pub fn to_promote(nodes: &[Self], wishes: &[NodeWish]) -> Vec<Self> {
        let managers = nodes.iter().filter(|node| node.counts).count();
        let offered = |node: &&Self| {
            wishes
                .iter()
                .any(|wish| *wish.node() == node.id && wish.availability() == "active")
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
