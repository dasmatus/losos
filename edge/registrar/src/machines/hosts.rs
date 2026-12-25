//! Which Swarm node is which enrolled box. The engine label `losos.node` is
//! only what a box says of itself, so any box could take another's name. The
//! edge writes a label of its own instead, on the node whose id the box gave
//! over `/cluster/join` with its own token.

use std::collections::BTreeMap;

use serde_json::Value;

use crate::window::ComputeWindow;

/// The enrolled boxes, by name.
#[derive(losos_fields::Fields)]
#[fields(names(value), new)]
pub struct Hosts<'a>(&'a BTreeMap<String, ComputeWindow>);

impl Hosts<'_> {
    /// The node label that names the box. A machine is pinned to it.
    #[must_use]
    pub fn label() -> &'static str {
        "losos.appliance"
    }

    /// `said` when it can be a node id, which is short and plain.
    #[must_use]
    pub fn node_id(said: Option<String>) -> Option<String> {
        said.filter(|id| {
            (1..=64).contains(&id.len()) && id.bytes().all(|byte| byte.is_ascii_alphanumeric())
        })
    }

    /// The box `node` is: the one that gave this node's id, when the node
    /// carries its name too. So neither can speak for the other.
    #[must_use]
    pub fn owner<'n>(&self, node: &'n Value) -> Option<&'n str> {
        let name = node["Description"]["Engine"]["Labels"]["losos.node"].as_str()?;
        let said = self.0.get(name)?.node_id().as_deref()?;
        (node["ID"].as_str() == Some(said)).then_some(name)
    }

    /// The nodes whose label is not their owner, and what it should be.
    #[must_use]
    pub fn wrong<'n>(&self, nodes: &'n [Value]) -> Vec<(&'n Value, Option<&'n str>)> {
        let told = nodes.iter().map(|node| (node, self.owner(node)));
        told.filter(|(node, owner)| node["Spec"]["Labels"][Self::label()].as_str() != *owner)
            .collect()
    }
}

#[cfg(test)]
mod tests;
