//! The Swarm as the admin pages show it.

use crate::{Swarm, SwarmNode};
use alloc::string::String;
use alloc::vec::Vec;
use serde::Serialize;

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

impl SwarmStatus {
    fn bare(available: bool, state: &str, advertise_addr: Option<String>) -> Self {
        Self {
            available,
            state: state.into(),
            cluster: None,
            advertise_addr,
            managers: Vec::new(),
            worker_token: None,
            manager_token: None,
            nodes: Vec::new(),
        }
    }

    /// A box whose docker-mesh is not running yet but starts on demand:
    /// alone, so the page offers to start or join a Swarm.
    #[must_use]
    pub fn idle(advertise_addr: Option<String>) -> Self {
        Self::bare(true, "alone", advertise_addr)
    }

    /// An engine that does not answer.
    #[must_use]
    pub fn unavailable(advertise_addr: Option<String>) -> Self {
        Self::bare(false, "unavailable", advertise_addr)
    }

    /// An engine standing at `swarm`, with a manager's tokens only when
    /// asked for. Its nodes are the caller's to add: they are a second
    /// question to the engine.
    #[must_use]
    pub fn of(swarm: Swarm, advertise_addr: Option<String>, include_tokens: bool) -> Self {
        let mut status = Self::bare(true, "", advertise_addr);
        match swarm {
            Swarm::Alone => status.state = "alone".into(),
            Swarm::Worker { cluster } => {
                status.state = "worker".into();
                status.cluster = Some(cluster);
            }
            Swarm::Manager { cluster, join } => {
                status.state = "manager".into();
                status.cluster = Some(cluster);
                status.managers = join.managers;
                if include_tokens {
                    status.worker_token = Some(join.worker_token);
                    status.manager_token = Some(join.manager_token);
                }
            }
            Swarm::Other { word } => status.state = word,
        }
        status
    }
}
