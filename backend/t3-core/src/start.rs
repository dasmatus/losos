//! What the worker needs to start an agent.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use crate::{Agent, Broken};

/// The agent's command, as the shim was called. It is sent once the
/// session's folders are in step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Start {
    agent: Agent,
    arguments: Vec<String>,
    environment: BTreeMap<String, String>,
    folder: String,
    ports: BTreeSet<u16>,
}

impl Start {
    /// Start `agent` in `folder`.
    #[must_use]
    pub fn new(agent: Agent, arguments: Vec<String>, folder: String) -> Self {
        Self {
            agent,
            arguments,
            environment: BTreeMap::new(),
            folder,
            ports: BTreeSet::new(),
        }
    }

    /// With these variables, less those of the edge's own machine.
    #[must_use]
    pub fn environment(mut self, all: impl IntoIterator<Item = (String, String)>) -> Self {
        let travelling = all
            .into_iter()
            .filter(|(name, _)| crate::Environment::travels(name));
        self.environment.extend(travelling);
        self
    }

    /// With these loopback ports of the edge carried to the agent.
    #[must_use]
    pub fn ports(mut self, ports: impl IntoIterator<Item = u16>) -> Self {
        self.ports.extend(ports);
        self
    }

    /// Which agent.
    #[must_use]
    pub fn agent(&self) -> Agent {
        self.agent
    }

    /// Its arguments.
    #[must_use]
    pub fn arguments(&self) -> &[String] {
        &self.arguments
    }

    /// The variables it gets on top of the machine's own.
    pub fn variables(&self) -> impl Iterator<Item = (&str, &str)> {
        self.environment
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_str()))
    }

    /// The folder it starts in.
    #[must_use]
    pub fn folder(&self) -> &str {
        &self.folder
    }

    /// The edge's ports it may reach at the same address.
    pub fn carried(&self) -> impl Iterator<Item = u16> + '_ {
        self.ports.iter().copied()
    }

    pub(crate) fn pack(&self) -> Result<Vec<u8>, Broken> {
        serde_json::to_vec(self).map_err(|_| Broken::Unreadable)
    }

    pub(crate) fn unpack(body: &[u8]) -> Result<Self, Broken> {
        serde_json::from_slice(body).map_err(|_| Broken::Unreadable)
    }
}
