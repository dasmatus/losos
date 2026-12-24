//! What a Swarm's managers keep true of every node a box offers for: the
//! `losos.*` labels that place work, and whether the node takes work at
//! all. A box about to reboot or be erased asks to be drained in its offer,
//! and waits until its tasks have moved before it goes down.

use super::{Daemon, Offer};
use anyhow::Context as _;
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// What one node should look like, from its box's offer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeWish {
    /// The box that signed the offer.
    pub owner: String,
    pub node: String,
    pub labels: BTreeMap<String, String>,
    pub availability: &'static str,
}

impl NodeWish {
    /// The label that names a node's box, on the node and on its engine.
    #[must_use]
    pub fn box_label() -> &'static str {
        "losos.box"
    }

    /// Whether a box may say this of its own node. Any other label is not
    /// lososd's, and its box's name comes from the signature.
    fn is_told(key: &str) -> bool {
        matches!(key, "losos.kvm" | "losos.sharing")
    }

    /// Whether `id` is an id as Docker writes one. It becomes part of a
    /// request's first line, where a space or a line break would splice it.
    fn is_node_id(id: &str) -> bool {
        (1..=64).contains(&id.len()) && id.bytes().all(|byte| byte.is_ascii_alphanumeric())
    }

    /// One wish per offer that names its node, this box's own included.
    #[must_use]
    pub fn from_offers(own: &str, mine: &Offer, heard: &[(String, Offer)]) -> Vec<Self> {
        std::iter::once((own, mine))
            .chain(heard.iter().map(|(name, offer)| (name.as_str(), offer)))
            .filter_map(|(owner, offer)| {
                let node = offer.node.clone().filter(|id| Self::is_node_id(id))?;
                let told = offer.labels.iter().filter(|(key, _)| Self::is_told(key));
                let mut labels: BTreeMap<String, String> = told
                    .map(|(key, value)| (key.clone(), value.clone()))
                    .collect();
                labels.insert(Self::box_label().to_owned(), owner.to_owned());
                let availability = if offer.drain { "drain" } else { "active" };
                Some(Self {
                    owner: owner.to_owned(),
                    node,
                    labels,
                    availability,
                })
            })
            .collect()
    }

    /// Whether `node`, as its engine describes it, is the wishing box's own.
    /// The offer alone could name any box's node.
    #[must_use]
    pub fn is_for(&self, node: &Value) -> bool {
        node["Description"]["Engine"]["Labels"][Self::box_label()].as_str() == Some(&self.owner)
    }

    /// The node's spec with this wish applied, or `None` when it already
    /// matches. lososd sets its own labels and keeps every other one, the
    /// edge's `losos.window` among them.
    #[must_use]
    pub fn apply(&self, spec: &Value) -> Option<Value> {
        let mut labels: BTreeMap<String, String> = spec["Labels"]
            .as_object()
            .map(|all| {
                all.iter()
                    .map(|(key, value)| (key.clone(), value.as_str().unwrap_or("").to_owned()))
                    .collect()
            })
            .unwrap_or_default();
        labels.extend(self.labels.clone());
        let ours = labels.contains_key(Self::drained());
        let availability = self.availability_over(&spec["Availability"], ours);
        // A drain is ours if we make it, or we made it before.
        let was_drained = spec["Availability"] == "drain";
        if self.availability == "drain" && (ours || !was_drained) {
            labels.insert(Self::drained().to_owned(), "1".to_owned());
        } else {
            labels.remove(Self::drained());
        }
        let mut wanted = spec.clone();
        wanted["Labels"] = json!(labels);
        wanted["Availability"] = json!(availability);
        let had = if spec["Labels"].is_null() {
            json!({})
        } else {
            spec["Labels"].clone()
        };
        let same = wanted["Labels"] == had && spec["Availability"] == wanted["Availability"];
        (!same).then_some(wanted)
    }

    /// The label that marks a drain lososd made, so only that drain is undone.
    #[must_use]
    pub fn drained() -> &'static str {
        "losos.drained"
    }

    /// The availability to set over the node's own. A drain wish drains; an
    /// active wish undoes only a drain lososd made (`ours`), so a drain or
    /// pause an operator set by hand stays as they set it.
    fn availability_over(&self, now: &Value, ours: bool) -> String {
        match (self.availability, now.as_str()) {
            ("active", Some("drain")) if ours => "active".to_owned(),
            ("active", Some(other)) => other.to_owned(),
            (wished, _) => wished.to_owned(),
        }
    }
}

impl Daemon {
    /// This engine's node id in its Swarm and whether it starts containers
    /// in KVM, from `/info`.
    ///
    /// # Errors
    /// The socket refuses.
    pub fn node_facts(&self) -> anyhow::Result<(Option<String>, bool)> {
        let info = self.expect_ok("GET", "/info", None)?;
        let node = info["Swarm"]["NodeID"]
            .as_str()
            .filter(|id| !id.is_empty())
            .map(str::to_owned);
        Ok((node, info["DefaultRuntime"] == "krun"))
    }

    /// Bring every node a wish names in line with it; only a manager can.
    /// A node this Swarm does not have is skipped.
    ///
    /// # Errors
    /// The engine refuses an update.
    pub fn tend(&self, wishes: &[NodeWish]) -> anyhow::Result<()> {
        for wish in wishes {
            let path = format!("/nodes/{}", wish.node);
            let Ok(current) = self.expect_ok("GET", &path, None) else {
                continue;
            };
            if !wish.is_for(&current) {
                tracing::debug!("swarm: {} asks for a node that is not its", wish.owner);
                continue;
            }
            let Some(spec) = wish.apply(&current["Spec"]) else {
                continue;
            };
            let version = current["Version"]["Index"]
                .as_u64()
                .context("the node has no version")?;
            self.expect_ok(
                "POST",
                &format!("{path}/update?version={version}"),
                Some(&spec),
            )?;
            let host = current["Description"]["Hostname"].as_str().unwrap_or("?");
            tracing::info!("swarm: {host} is now {}", wish.availability);
        }
        Ok(())
    }

    /// How many Swarm tasks run on this engine right now.
    ///
    /// # Errors
    /// The socket refuses.
    pub fn tasks_here(&self) -> anyhow::Result<usize> {
        let filter = r#"{"label":["com.docker.swarm.task.id"]}"#;
        let encoded =
            percent_encoding::utf8_percent_encode(filter, percent_encoding::NON_ALPHANUMERIC);
        let path = format!("/containers/json?filters={encoded}");
        let running = self.expect_ok("GET", &path, None)?;
        Ok(running.as_array().map_or(0, Vec::len))
    }
}
