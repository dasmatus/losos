//! What each replica is doing, in the few words the page draws.

use serde::Serialize;
use serde_json::Value;

use crate::engine::Task;

/// One replica and its word.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReplicaStatus {
    pub name: String,
    pub status: String,
}

impl ReplicaStatus {
    #[must_use]
    pub fn is_running(&self) -> bool {
        self.status == "Running"
    }
}

/// The market's services and their tasks, as Swarm listed them.
#[derive(Debug)]
pub struct Seen {
    pub services: Vec<Value>,
    pub tasks: Vec<Task>,
}

impl Seen {
    /// The status of each of `names`, in that order.
    #[must_use]
    pub fn statuses(&self, names: Vec<String>) -> Vec<ReplicaStatus> {
        names
            .into_iter()
            .map(|name| ReplicaStatus {
                status: self.word(&name).to_string(),
                name,
            })
            .collect()
    }

    /// A machine that keeps failing is `Failed`; one that Swarm is starting,
    /// for the first time or again, is `Preparing` until QEMU runs: Swarm's
    /// `running` waits for the health check, and is `starting` before.
    fn word(&self, name: &str) -> &'static str {
        let mut all = self.services.iter();
        let Some(service) = all.find(|service| service["Spec"]["Name"] == name) else {
            return "Preparing";
        };
        let wanted = &service["Spec"]["Mode"]["Replicated"]["Replicas"];
        if wanted.as_u64() == Some(0) {
            return "Stopped";
        }
        let mine = || {
            self.tasks
                .iter()
                .filter(|task| service["ID"] == *task.service)
        };
        if mine().any(|task| task.state == "running" && task.desired == "running") {
            return "Running";
        }
        let failed = mine().filter(|task| matches!(task.state.as_str(), "failed" | "rejected"));
        if failed.count() > 2 {
            "Failed"
        } else {
            "Preparing"
        }
    }
}
