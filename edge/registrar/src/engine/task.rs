//! One task of a Swarm service: a container Swarm placed, or tries to.

use serde_json::Value;

/// A task as `GET /tasks` reports it, reduced to what an order shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub id: String,
    pub service: String,
    pub node: Option<String>,
    /// Docker's word: `running`, `pending`, `preparing`, `failed`, ...
    pub state: String,
    /// What Swarm wants of it: `running`, `shutdown`, `complete`, ...
    pub desired: String,
    /// Why it failed or waits, in Docker's words; empty when it is well.
    pub error: String,
    pub exit_code: Option<i64>,
    /// When it was made, RFC 3339 in UTC, so text order is time order.
    pub created: String,
}

impl Task {
    /// Whether its container has ended, or never came to be. One on a box
    /// that is out of reach may still run, so Docker's word stands.
    #[must_use]
    pub fn is_over(&self) -> bool {
        matches!(
            self.state.as_str(),
            "complete" | "shutdown" | "failed" | "rejected" | "remove"
        )
    }

    /// Read one entry of the list; `None` without an id.
    #[must_use]
    pub fn read(entry: &Value) -> Option<Self> {
        let text = |value: &Value| value.as_str().unwrap_or_default().to_string();
        let status = &entry["Status"];
        Some(Self {
            id: entry["ID"].as_str()?.to_string(),
            service: text(&entry["ServiceID"]),
            node: entry["NodeID"]
                .as_str()
                .filter(|node| !node.is_empty())
                .map(str::to_string),
            state: text(&status["State"]),
            desired: text(&entry["DesiredState"]),
            error: text(&status["Err"]),
            exit_code: status["ContainerStatus"]["ExitCode"].as_i64(),
            created: text(&entry["CreatedAt"]),
        })
    }
}
