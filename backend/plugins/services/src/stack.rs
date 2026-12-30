//! The stacks on one account's Docker, from what its Swarm says of its
//! services and tasks.

use alloc::{
    collections::BTreeMap,
    format,
    string::{String, ToString},
    vec::Vec,
};
use losos_states::State;
use serde_json::Value;

/// One stack: how many copies its services want, how many run, and why the
/// ones that ended did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Stack {
    wanted: u64,
    /// Whether a service has fewer copies up than it wants.
    short: bool,
    /// Copies in Swarm's history that failed.
    broken: u64,
    /// The newest failure: when it was, and Swarm's words.
    last: Option<(String, String)>,
}

impl Stack {
    fn add_service(&mut self, service: &Value) {
        let count = |key: &str| service["ServiceStatus"][key].as_u64().unwrap_or(0);
        let wanted = count("DesiredTasks");
        self.wanted += wanted;
        self.short |= count("RunningTasks") + count("CompletedTasks") < wanted;
    }

    fn add_task(&mut self, task: &Value) {
        let status = &task["Status"];
        let state = State::read(status["State"].as_str().unwrap_or_default());
        if !matches!(state, State::Failed | State::Rejected) {
            return;
        }
        self.broken += 1;
        let said = |field: &Value| field.as_str().unwrap_or_default().to_string();
        let ended = (said(&status["Timestamp"]), said(&status["Err"]));
        if self.last.as_ref().is_none_or(|(when, _)| *when < ended.0) {
            self.last = Some(ended);
        }
    }

    /// How it stands. One copy that failed may be a slow start; two in a row
    /// with none up are a service that does not work.
    #[must_use]
    pub fn state(&self) -> State {
        if self.wanted == 0 {
            State::Stopped
        } else if !self.short {
            State::Running
        } else if self.broken >= 2 {
            State::Failed
        } else {
            State::Starting
        }
    }

    /// Why it does not run, in words for its owner.
    #[must_use]
    pub fn problem(&self) -> Option<String> {
        let (_, said) = self.last.as_ref()?;
        let said = said.trim_start_matches("task: ");
        if let Some(code) = said
            .strip_prefix("non-zero exit (")
            .and_then(|rest| rest.split(')').next())
        {
            return Some(format!("It keeps stopping by itself (exit code {code})."));
        }
        if said.contains("unhealthy") {
            return Some("It runs but does not pass its own health check.".into());
        }
        (!said.is_empty()).then(|| said.to_string())
    }
}

/// Every stack of one account, by name.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Stacks(BTreeMap<String, Stack>);

impl Stacks {
    /// From the answers of `/services?status=true` and `/tasks`.
    #[must_use]
    pub fn parse(services: &Value, tasks: &Value) -> Self {
        let mut stacks: BTreeMap<String, Stack> = BTreeMap::new();
        let mut names: BTreeMap<&str, &str> = BTreeMap::new();
        for service in Self::rows(services) {
            let label = &service["Spec"]["Labels"]["com.docker.stack.namespace"];
            let (Some(id), Some(name)) = (service["ID"].as_str(), label.as_str()) else {
                continue;
            };
            names.insert(id, name);
            stacks
                .entry(name.to_string())
                .or_default()
                .add_service(service);
        }
        for task in Self::rows(tasks) {
            let name = task["ServiceID"].as_str().and_then(|id| names.get(id));
            if let Some(stack) = name.and_then(|name| stacks.get_mut(*name)) {
                stack.add_task(task);
            }
        }
        Self(stacks)
    }

    fn rows(answer: &Value) -> &[Value] {
        answer.as_array().map_or_default(Vec::as_slice)
    }

    /// The stack called `name`.
    #[must_use]
    pub fn named(&self, name: &str) -> Option<&Stack> {
        self.0.get(name)
    }
}
