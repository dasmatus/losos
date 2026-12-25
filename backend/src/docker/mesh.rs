//! The Docker Swarm mesh behind `GET /api/swarm` and the join/leave routes.

use super::{Engine, Swarm, SwarmStatus};
use losos_docker_core::Overlay;

/// The box's Swarm mesh: its address, and where the engine stands.
pub struct Mesh;

impl Mesh {
    /// The box's LAN address, found by asking the kernel which source address a
    /// route off-box would use. `None` when there is no route or only loopback.
    #[must_use]
    pub fn detect_advertise_addr() -> Option<String> {
        let socket = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
        socket.connect("192.0.2.1:80").ok()?;
        Overlay::advertised(socket.local_addr().ok()?.ip())
    }

    /// The status of a box whose docker-mesh is not running yet but starts on
    /// demand: alone, so the page offers to start or join a Swarm.
    #[must_use]
    pub fn idle() -> SwarmStatus {
        SwarmStatus::idle(Self::detect_advertise_addr())
    }

    /// Where the engine stands in its Swarm, with nodes and optionally tokens.
    /// A socket that refuses becomes `available: false`, never an error.
    pub fn status_of(engine: &dyn Engine, include_tokens: bool) -> SwarmStatus {
        let advertise_addr = Self::detect_advertise_addr();
        let Ok(swarm) = engine.swarm() else {
            return SwarmStatus::unavailable(advertise_addr);
        };
        let is_manager = matches!(swarm, Swarm::Manager { .. });
        let mut status = SwarmStatus::of(swarm, advertise_addr, include_tokens);
        if is_manager {
            status.set_nodes(engine.swarm_nodes().unwrap_or_default());
        }
        status
    }
}
