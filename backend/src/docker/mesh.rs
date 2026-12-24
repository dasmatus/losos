//! The Docker Swarm mesh behind `GET /api/swarm` and the join/leave routes.

use super::{Engine, Swarm, SwarmStatus};
use anyhow::bail;

/// The box's Swarm mesh: its address, where the engine stands, and join checks.
pub struct Mesh;

impl Mesh {
    /// The box's LAN address, found by asking the kernel which source address a
    /// route off-box would use. `None` when there is no route or only loopback.
    #[must_use]
    pub fn detect_advertise_addr() -> Option<String> {
        let socket = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
        socket.connect("192.0.2.1:80").ok()?;
        let ip = socket.local_addr().ok()?.ip();
        (!ip.is_loopback() && !ip.is_unspecified()).then(|| ip.to_string())
    }

    /// The status of a box whose docker-mesh is not running yet but starts on
    /// demand: alone, so the page offers to start or join a Swarm.
    #[must_use]
    pub fn idle() -> SwarmStatus {
        SwarmStatus {
            available: true,
            state: "alone".into(),
            cluster: None,
            advertise_addr: Self::detect_advertise_addr(),
            managers: Vec::new(),
            worker_token: None,
            manager_token: None,
            nodes: Vec::new(),
        }
    }

    /// Where the engine stands in its Swarm, with nodes and optionally tokens.
    /// A socket that refuses becomes `available: false`, never an error.
    pub fn status_of(engine: &dyn Engine, include_tokens: bool) -> SwarmStatus {
        let advertise_addr = Self::detect_advertise_addr();
        let Ok(swarm) = engine.swarm() else {
            return SwarmStatus {
                available: false,
                state: "unavailable".into(),
                cluster: None,
                advertise_addr,
                managers: Vec::new(),
                worker_token: None,
                manager_token: None,
                nodes: Vec::new(),
            };
        };
        let mut status = SwarmStatus {
            available: true,
            state: String::new(),
            cluster: None,
            advertise_addr,
            managers: Vec::new(),
            worker_token: None,
            manager_token: None,
            nodes: Vec::new(),
        };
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
                status.nodes = engine.swarm_nodes().unwrap_or_default();
            }
            Swarm::Other { word } => status.state = word,
        }
        status
    }

    /// Check a join request: a `host:port` manager and a non-empty token.
    ///
    /// # Errors
    /// The manager is not `host:port`, or the token is empty.
    pub fn validate_join(manager: &str, token: &str) -> anyhow::Result<(String, String)> {
        let manager = manager.trim();
        let token = token.trim();
        let Some((host, port)) = manager.rsplit_once(':') else {
            bail!("manager must be host:port");
        };
        if host.is_empty() || port.parse::<u16>().is_err() {
            bail!("manager must be host:port");
        }
        if token.is_empty() {
            bail!("token must not be empty");
        }
        Ok((manager.to_string(), token.to_string()))
    }
}
