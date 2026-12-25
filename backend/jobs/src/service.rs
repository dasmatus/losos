//! The Swarm service a job becomes.

use alloc::string::{String, ToString};
use alloc::{format, vec, vec::Vec};
use serde_json::{json, Map, Value};

use crate::Ask;

/// Where a job runs, and the labels it is found by again.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(build)]
pub struct Place<'a> {
    /// The service's name, unique on the Swarm.
    name: &'a str,
    /// The `losos.node` label of the box whose engine must take it.
    node: &'a str,
    /// Run only while the box's compute window is open.
    windowed: bool,
    /// Further labels, by name: whose job it is, what pays for it.
    labels: &'a [(&'a str, &'a str)],
}

/// What a job's container is held to, whoever asked for it.
enum Fence {
    Processes,
    ScratchBytes,
    /// Seconds between the stop signal and the kill.
    StopSeconds,
}

impl Fence {
    fn value(&self) -> u64 {
        match self {
            Self::Processes => 512,
            Self::ScratchBytes => 256 << 20,
            Self::StopSeconds => 10,
        }
    }
}

impl Place<'_> {
    /// The label every job carries, for listing them.
    #[must_use]
    pub fn marker() -> &'static str {
        "losos.job"
    }

    /// The `ServiceSpec` for `POST /services/create`: one task, run once, as
    /// nobody, on a read-only root with no capabilities and no network, on
    /// one box, with its size reserved and enforced.
    #[must_use]
    pub fn spec(&self, ask: &Ask) -> Value {
        let labels = self.labels();
        let size = json!({
            "NanoCPUs": u64::from(ask.vcpu()) * 1_000_000_000,
            "MemoryBytes": u64::from(ask.memory_mib()) << 20,
        });
        let mut limits = size.clone();
        limits["Pids"] = json!(Fence::Processes.value());
        json!({
            "Name": self.name,
            "Labels": labels,
            "Mode": { "ReplicatedJob": { "MaxConcurrent": 1, "TotalCompletions": 1 } },
            "TaskTemplate": {
                "ContainerSpec": Self::container(ask, &labels),
                "RestartPolicy": { "Condition": "none" },
                "Placement": { "Constraints": self.constraints() },
                "Resources": { "Limits": limits, "Reservations": size },
                "LogDriver": {
                    "Name": "json-file",
                    "Options": { "max-size": "1m", "max-file": "2" }
                }
            }
        })
    }

    fn labels(&self) -> Map<String, Value> {
        self.labels
            .iter()
            .copied()
            .chain([(Self::marker(), self.name)])
            .map(|(key, value)| (key.to_string(), json!(value)))
            .collect()
    }

    fn constraints(&self) -> Vec<String> {
        let mut rules = vec![format!("engine.labels.losos.node=={}", self.node)];
        if self.windowed {
            rules.push("node.labels.losos.window==open".to_string());
        }
        rules
    }

    fn container(ask: &Ask, labels: &Map<String, Value>) -> Value {
        let mut container = json!({
            "Image": ask.image(),
            "Labels": labels,
            "User": "65534:65534",
            "ReadOnly": true,
            "Init": true,
            "CapabilityDrop": ["ALL"],
            "Privileges": { "NoNewPrivileges": true },
            "StopGracePeriod": Fence::StopSeconds.value() * 1_000_000_000,
            "Mounts": [{
                "Type": "tmpfs",
                "Target": "/tmp",
                "TmpfsOptions": { "SizeBytes": Fence::ScratchBytes.value(), "Mode": 0o1777 }
            }]
        });
        if !ask.command().is_empty() {
            container["Command"] = json!(ask.command());
        }
        container
    }
}
