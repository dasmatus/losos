//! The boxes of the Swarm that can take a job.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde::Serialize;
use serde_json::Value;

/// One box of the Swarm that can take a job.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get(node), build)]
pub struct JobBox {
    /// The engine's `losos.node` label, which places the job.
    node: String,
    name: String,
    ready: bool,
    vcpus: u64,
    memory_mib: u64,
}

impl JobBox {
    /// Read `GET /nodes`. A node without the label is not a box of ours.
    #[must_use]
    pub fn read(nodes: &Value) -> Vec<Self> {
        let nodes = nodes.as_array().into_iter().flatten();
        nodes.filter_map(Self::from_node).collect()
    }

    fn from_node(node: &Value) -> Option<Self> {
        let about = &node["Description"];
        let word = |value: &Value| value.as_str().unwrap_or_default().to_string();
        let size = &about["Resources"];
        let vcpus = size["NanoCPUs"].as_u64().unwrap_or_default() / 1_000_000_000;
        let memory = size["MemoryBytes"].as_u64().unwrap_or_default();
        let label = about["Engine"]["Labels"]["losos.node"].as_str()?;
        Some(Self {
            node: label.to_string(),
            name: word(&about["Hostname"]),
            ready: node["Status"]["State"] == "ready" && node["Spec"]["Availability"] == "active",
            vcpus,
            memory_mib: memory >> 20,
        })
    }
}

#[cfg(test)]
mod tests;
