//! What each replica is doing, in the few words the page draws.

use losos_states::State;
use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};
use serde_json::Value;

use crate::engine::Task;

/// One replica and its word.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplicaStatus {
    name: String,
    status: State,
}

impl ReplicaStatus {
    #[must_use]
    pub fn is_running(&self) -> bool {
        self.status == State::Running
    }

    /// The page reads these words with a capital letter.
    fn shown(&self) -> &'static str {
        match self.status {
            State::Running => "Running",
            State::Failed => "Failed",
            State::Stopped => "Stopped",
            _ => "Preparing",
        }
    }
}

impl Serialize for ReplicaStatus {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut fields = serializer.serialize_struct("ReplicaStatus", 2)?;
        fields.serialize_field("name", &self.name)?;
        fields.serialize_field("status", self.shown())?;
        fields.end()
    }
}

/// The market's services and their tasks, as Swarm listed them.
#[derive(Debug, losos_fields::Fields)]
#[fields(get(services), set(tasks), edit(services), new)]
pub struct Seen {
    services: Vec<Value>,
    tasks: Vec<Task>,
}

impl Seen {
    /// The status of each of `names`, in that order.
    #[must_use]
    pub fn statuses(&self, names: Vec<String>) -> Vec<ReplicaStatus> {
        names
            .into_iter()
            .map(|name| ReplicaStatus {
                status: self.word(&name),
                name,
            })
            .collect()
    }

    /// A machine that keeps failing is `Failed`; one that Swarm is starting,
    /// for the first time or again, is `Preparing` until QEMU runs: Swarm's
    /// `running` waits for the health check, and is `starting` before.
    fn word(&self, name: &str) -> State {
        let mut all = self.services.iter();
        let Some(service) = all.find(|service| service["Spec"]["Name"] == name) else {
            return State::Preparing;
        };
        let wanted = &service["Spec"]["Mode"]["Replicated"]["Replicas"];
        if wanted.as_u64() == Some(0) {
            return State::Stopped;
        }
        let mine = || {
            self.tasks
                .iter()
                .filter(|task| service["ID"] == *task.service())
        };
        if mine().any(|task| *task.state() == State::Running && *task.desired() == State::Running) {
            return State::Running;
        }
        let failed = mine().filter(|task| matches!(*task.state(), State::Failed | State::Rejected));
        if failed.count() > 2 {
            State::Failed
        } else {
            State::Preparing
        }
    }
}
