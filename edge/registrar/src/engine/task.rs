//! One task of a Swarm service: a container Swarm placed, or tries to.

use losos_states::State;
use serde_json::Value;

/// A task as `GET /tasks` reports it, reduced to what an order shows.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(
    get(service, node, state, desired, error, exit_code),
    edit(state),
    build
)]
pub struct Task {
    id: String,
    service: String,
    node: Option<String>,
    /// Docker's word: `running`, `pending`, `preparing`, `failed`, ...
    state: State,
    /// What Swarm wants of it: `running`, `shutdown`, `complete`, ...
    desired: State,
    /// Why it failed or waits, in Docker's words; empty when it is well.
    error: String,
    exit_code: Option<i64>,
    /// When it was made, RFC 3339 in UTC, so text order is time order.
    created: String,
}

impl Task {
    /// Whether its container has ended, or never came to be. One on a box
    /// that is out of reach may still run, so Docker's word stands.
    #[must_use]
    pub fn is_over(&self) -> bool {
        self.state.is_over()
    }

    /// Read one entry of the list; `None` without an id.
    #[must_use]
    pub fn read(entry: &Value) -> Option<Self> {
        let text = |value: &Value| value.as_str().unwrap_or_default().to_string();
        let state = |value: &Value| State::read(value.as_str().unwrap_or_default());
        let status = &entry["Status"];
        Some(Self {
            id: entry["ID"].as_str()?.to_string(),
            service: text(&entry["ServiceID"]),
            node: entry["NodeID"]
                .as_str()
                .filter(|node| !node.is_empty())
                .map(str::to_string),
            state: state(&status["State"]),
            desired: state(&entry["DesiredState"]),
            error: text(&status["Err"]),
            exit_code: status["ContainerStatus"]["ExitCode"].as_i64(),
            created: text(&entry["CreatedAt"]),
        })
    }
}
