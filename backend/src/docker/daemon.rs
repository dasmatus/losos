//! [`Engine`] over a daemon's Unix socket, Docker's Engine API.

use super::{Account, Engine, Request, Swarm, SwarmJoin, SwarmNode};
use losos_docker_core::{Overlay, Reply};
use std::path::PathBuf;

/// One account's daemon, reached at its socket.
#[derive(Clone, Debug, losos_fields::Fields)]
#[fields(get, new)]
pub struct Daemon {
    socket: PathBuf,
}

impl Daemon {
    /// The daemon of `account`, at the socket modules/docker.nix makes.
    #[must_use]
    pub fn of(account: Account) -> Self {
        Self {
            socket: PathBuf::from(account.socket()),
        }
    }

    /// The address the box wrote at boot (`modules/docker/swarm-link.nix`).
    fn overlay() -> Overlay {
        let dir = std::env::var("LOSOS_SWARM_NET_DIR")
            .unwrap_or_else(|_| "/run/losos-swarm-net".to_string());
        Overlay::read(&std::fs::read_to_string(format!("{dir}/address")).unwrap_or_default())
    }
}

impl Engine for Daemon {
    fn version(&self) -> anyhow::Result<String> {
        Ok(Reply::engine_version(&self.ask(&Request::version())?)?)
    }

    fn swarm(&self) -> anyhow::Result<Swarm> {
        let info = self.ask(&Request::info())?;
        Swarm::read(&info, || self.ask(&Request::swarm()))
    }

    fn swarm_init(&self, advertise: &str) -> anyhow::Result<()> {
        let overlay = Self::overlay();
        self.ask(&Request::init(overlay, advertise))?;
        let made = self.reply(&Request::mesh_network(overlay))?;
        Ok(made.network()?)
    }

    fn swarm_join(&self, join: &SwarmJoin, advertise: &str) -> anyhow::Result<()> {
        self.swarm_join_token(join.managers(), join.worker_token(), advertise)
    }

    fn swarm_nodes(&self) -> anyhow::Result<Vec<SwarmNode>> {
        Ok(SwarmNode::all_of(&self.ask(&Request::nodes())?))
    }

    fn swarm_join_token(
        &self,
        managers: &[String],
        token: &str,
        advertise: &str,
    ) -> anyhow::Result<()> {
        self.ask(&Request::join(Self::overlay(), managers, token, advertise))?;
        Ok(())
    }

    fn swarm_services(&self) -> anyhow::Result<usize> {
        let answer = self.ask(&Request::services())?;
        Ok(answer.as_array().map_or(0, Vec::len))
    }

    fn swarm_leave(&self) -> anyhow::Result<()> {
        Ok(self.reply(&Request::leave())?.left()?)
    }
}
