//! The boxes of the Swarm that can take a job.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde::Serialize;
use serde_json::Value;

/// One box of the Swarm that can take a job.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct JobBox {
    /// The engine's `losos.node` label, which places the job.
    pub node: String,
    pub name: String,
    pub ready: bool,
    pub vcpus: u64,
    pub memory_mib: u64,
}

impl JobBox {
    /// Read `GET /nodes`. A node without the label is not a box of ours.
    #[must_use]
    pub fn read(nodes: &Value) -> Vec<Self> {
        let nodes = nodes.as_array().into_iter().flatten();
        nodes.filter_map(Self::node).collect()
    }

    fn node(node: &Value) -> Option<Self> {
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
mod tests {
    use super::*;

    #[test]
    fn only_labelled_nodes_are_boxes_and_a_drained_one_is_not_ready() {
        let node = |label: &str, availability: &str| {
            serde_json::json!({
                "Status": { "State": "ready" },
                "Spec": { "Availability": availability },
                "Description": {
                    "Hostname": "loft",
                    "Resources": { "NanoCPUs": 4_000_000_000_u64, "MemoryBytes": 8_u64 << 30 },
                    "Engine": { "Labels": { label: "loft-1" } },
                },
            })
        };
        let nodes = serde_json::json!([
            node("losos.node", "active"),
            node("another", "active"),
            node("losos.node", "drain"),
        ]);
        let taking = JobBox {
            node: "loft-1".into(),
            name: "loft".into(),
            ready: true,
            vcpus: 4,
            memory_mib: 8192,
        };
        let drained = JobBox {
            ready: false,
            ..taking.clone()
        };
        assert_eq!(JobBox::read(&nodes), [taking, drained]);
    }
}
