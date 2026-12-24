//! A Swarm as lososd sees it: where an engine stands, how another joins.

use serde::{Deserialize, Serialize};

/// Where one engine stands in a Swarm.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase", tag = "state")]
pub enum Swarm {
    /// In no Swarm.
    Alone,
    /// A worker of the Swarm with this id.
    Worker { cluster: String },
    /// A manager, with the tokens that let another engine join.
    Manager { cluster: String, join: SwarmJoin },
    /// Joining, leaving or failed: Docker's own word for it.
    Other { word: String },
}

impl Swarm {
    /// Whether the engine waits for its Swarm's unlock key.
    #[must_use]
    pub fn is_locked(&self) -> bool {
        matches!(self, Self::Other { word } if word == "locked")
    }
}

/// What an engine needs to join a Swarm: a manager and a token.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SwarmJoin {
    /// Managers' addresses, `host:2377`.
    pub managers: Vec<String>,
    pub worker_token: String,
    pub manager_token: String,
}

/// One node of the Swarm, as the engine's `/nodes` reports it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SwarmNode {
    pub id: String,
    pub hostname: String,
    pub role: String,
    pub status: String,
    pub availability: String,
    pub addr: String,
}

/// What `GET /api/swarm` reports: where the engine stands and who is in it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SwarmStatus {
    pub available: bool,
    pub state: String,
    pub cluster: Option<String>,
    pub advertise_addr: Option<String>,
    pub managers: Vec<String>,
    pub worker_token: Option<String>,
    pub manager_token: Option<String>,
    pub nodes: Vec<SwarmNode>,
}
