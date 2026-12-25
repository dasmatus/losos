//! A Swarm as lososd sees it: where an engine stands, how another joins.

use alloc::string::{String, ToString as _};
use alloc::vec::Vec;
use losos_states::State;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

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
    Other { word: State },
}

impl Swarm {
    /// Whether the engine waits for its Swarm's unlock key.
    #[must_use]
    pub fn is_locked(&self) -> bool {
        matches!(self, Self::Other { word } if *word == State::Locked)
    }

    /// Where the engine stands by its `/info`. A manager is asked for its
    /// `/swarm` too, whose tokens let another engine join.
    ///
    /// # Errors
    /// `tokens` could not get the answer.
    pub fn read<Refusal>(
        info: &Value,
        tokens: impl FnOnce() -> Result<Value, Refusal>,
    ) -> Result<Self, Refusal> {
        let text = |value: &Value| value.as_str().unwrap_or_default().to_string();
        let node = &info["Swarm"];
        let word = State::read(node["LocalNodeState"].as_str().unwrap_or_default());
        let cluster = text(&node["Cluster"]["ID"]);
        if word == State::Inactive {
            return Ok(Self::Alone);
        }
        if word != State::Active {
            return Ok(Self::Other { word });
        }
        if node["ControlAvailable"].as_bool() != Some(true) {
            return Ok(Self::Worker { cluster });
        }
        let tokens = tokens()?;
        let managers = node["RemoteManagers"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|manager| manager["Addr"].as_str().map(str::to_string))
            .collect();
        let join = SwarmJoin {
            managers,
            worker_token: text(&tokens["JoinTokens"]["Worker"]),
            manager_token: text(&tokens["JoinTokens"]["Manager"]),
        };
        Ok(Self::Manager { cluster, join })
    }
}

/// What an engine needs to join a Swarm: a manager and a token.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SwarmJoin {
    /// Managers' addresses, `host:2377`.
    pub managers: Vec<String>,
    pub worker_token: String,
    pub manager_token: String,
}

impl SwarmJoin {
    /// Check a typed join: a `host:port` manager and a non-empty token.
    ///
    /// # Errors
    /// The manager is not `host:port`, or the token is empty.
    pub fn check(manager: &str, token: &str) -> Result<(String, String), JoinError> {
        let manager = manager.trim();
        let token = token.trim();
        let (host, port) = manager.rsplit_once(':').ok_or(JoinError::Manager)?;
        if host.is_empty() || port.parse::<u16>().is_err() {
            return Err(JoinError::Manager);
        }
        if token.is_empty() {
            return Err(JoinError::Token);
        }
        Ok((manager.to_string(), token.to_string()))
    }
}

/// Why a typed join cannot be tried.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum JoinError {
    #[error("manager must be host:port")]
    Manager,
    #[error("token must not be empty")]
    Token,
}

#[cfg(test)]
mod tests {
    use super::SwarmJoin;

    #[test]
    fn a_join_needs_a_host_port_manager_and_a_token() {
        let joined = SwarmJoin::check(" 192.168.1.2:2377 ", " tok ").unwrap();
        assert_eq!(joined, ("192.168.1.2:2377".into(), "tok".into()));
        for bad in ["", "192.168.1.2", "host:port", ":2377"] {
            assert!(SwarmJoin::check(bad, "tok").is_err(), "{bad}");
        }
        assert!(SwarmJoin::check("192.168.1.2:2377", "  ").is_err());
    }
}
