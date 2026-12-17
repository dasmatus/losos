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

/// What an engine needs to join a Swarm: a manager and a token.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SwarmJoin {
    /// Managers' addresses, `host:2377`.
    pub managers: Vec<String>,
    pub worker_token: String,
    pub manager_token: String,
}
