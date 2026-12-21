//! lososd's way into the box's rootless Docker daemons (`modules/docker.nix`).
//!
//! One daemon per account, run by its homeless `docker-<account>` user; its
//! socket opens only for root, so lososd is the one caller. [`Engine`] is
//! what the rest of lososd asks; [`Daemon`] answers it over the socket.

mod account;
mod daemon;
mod engine;
pub mod mesh;
mod swarm;

pub use account::Account;
pub use daemon::Daemon;
pub use engine::Engine;
pub use swarm::{Swarm, SwarmJoin, SwarmNode, SwarmStatus};

#[cfg(test)]
mod tests;
