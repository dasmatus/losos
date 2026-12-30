//! lososd's way into the box's rootless Docker daemons (`modules/docker.nix`),
//! one per account. A daemon's socket opens only for root, so lososd is the
//! one caller: [`Engine`] is what it asks, [`Daemon`] answers over the socket.
//! What the answers mean and what follows from them is `losos_docker_core`.

mod autolock;
mod call;
mod daemon;
mod engine;
mod gateway_note;
mod hive;
mod leave;
mod lock;
pub mod mesh;
mod promote;
mod prune;
mod retry;
mod tend;
mod wake;

pub use daemon::Daemon;
pub use engine::Engine;
pub use gateway_note::GatewayNote;
pub use hive::HiveSwarm;
pub use lock::SwarmLock;
use losos_docker_core::Request;
pub use losos_docker_core::{
    Account, Gateway, LockState, NodeWish, Offer, Step, Swarm, SwarmJoin, SwarmNode, SwarmStatus,
    Unlocking,
};
pub use retry::Retry;

#[cfg(test)]
mod tests;
