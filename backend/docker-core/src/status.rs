//! The Swarm as the admin pages show it.

use crate::{Swarm, SwarmNode};
use alloc::string::String;
use alloc::vec::Vec;
use losos_states::State;
use serde::Serialize;

/// What `GET /api/swarm` reports: where the engine stands and who is in it.
#[derive(Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(
    get(
        available,
        state,
        cluster,
        managers,
        worker_token,
        manager_token,
        nodes
    ),
    set(worker_token, nodes),
    edit(state)
)]
#[serde(rename_all = "camelCase")]
pub struct SwarmStatus {
    available: bool,
    state: State,
    cluster: Option<String>,
    advertise_addr: Option<String>,
    managers: Vec<String>,
    worker_token: Option<String>,
    manager_token: Option<String>,
    nodes: Vec<SwarmNode>,
}

impl SwarmStatus {
    fn bare(available: bool, state: State, advertise_addr: Option<String>) -> Self {
        Self {
            available,
            state,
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
        Self::bare(true, State::Alone, advertise_addr)
    }

    /// An engine that does not answer.
    #[must_use]
    pub fn unavailable(advertise_addr: Option<String>) -> Self {
        Self::bare(false, State::Unavailable, advertise_addr)
    }

    /// An engine standing at `swarm`, with a manager's tokens only when
    /// asked for. Its nodes are the caller's to add: they are a second
    /// question to the engine.
    #[must_use]
    pub fn of(swarm: Swarm, advertise_addr: Option<String>, include_tokens: bool) -> Self {
        let mut status = Self::bare(true, State::Unknown, advertise_addr);
        match swarm {
            Swarm::Alone => status.state = State::Alone,
            Swarm::Worker { cluster } => {
                status.state = State::Worker;
                status.cluster = Some(cluster);
            }
            Swarm::Manager { cluster, join } => {
                status.state = State::Manager;
                status.cluster = Some(cluster);
                status.managers.clone_from(join.managers());
                if include_tokens {
                    status.worker_token = Some(join.worker_token().clone());
                    status.manager_token = Some(join.manager_token().clone());
                }
            }
            Swarm::Other { word } => status.state = word,
        }
        status
    }
}
