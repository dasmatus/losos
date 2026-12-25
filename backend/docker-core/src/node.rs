//! A node of the Swarm as Docker describes it.

use alloc::borrow::ToOwned as _;
use alloc::string::String;
use alloc::vec::Vec;
use losos_states::State;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// One node of the Swarm, as the engine's `/nodes` reports it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get(id, hostname, role, status), build)]
#[serde(rename_all = "camelCase")]
pub struct SwarmNode {
    id: String,
    hostname: String,
    role: String,
    status: State,
    availability: String,
    addr: String,
}

impl SwarmNode {
    /// Every node in a `/nodes` answer.
    #[must_use]
    pub fn all_of(answer: &Value) -> Vec<Self> {
        let nodes = answer.as_array().into_iter().flatten();
        nodes.map(Self::of).collect()
    }

    pub(crate) fn of(node: &Value) -> Self {
        let text = |value: &Value| value.as_str().unwrap_or_default().to_owned();
        Self {
            id: text(&node["ID"]),
            hostname: text(&node["Description"]["Hostname"]),
            role: Self::role_of(node),
            status: State::read(node["Status"]["State"].as_str().unwrap_or_default()),
            availability: text(&node["Spec"]["Availability"]),
            addr: text(&node["Status"]["Addr"]),
        }
    }

    /// A node's role as the Swarm lives it. A box whose join failed half way
    /// says `manager` in its spec for good, but Raft never took it in: it
    /// counts towards no quorum, and Docker refuses to demote it.
    fn role_of(node: &Value) -> String {
        let role = if node["ManagerStatus"].is_object() {
            "manager"
        } else {
            "worker"
        };
        role.to_owned()
    }
}

/// What a box says of its own node: its id in the Swarm, and whether its
/// engine starts containers in KVM.
#[derive(Clone, Debug, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct NodeFacts {
    node: Option<String>,
    kvm: bool,
}

impl NodeFacts {
    /// Out of the engine's `/info`.
    #[must_use]
    pub fn read(info: &Value) -> Self {
        let node = info["Swarm"]["NodeID"].as_str().filter(|id| !id.is_empty());
        Self {
            node: node.map(str::to_owned),
            kvm: info["DefaultRuntime"] == "krun",
        }
    }
}
