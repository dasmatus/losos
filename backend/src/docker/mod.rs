//! lososd's way into the box's rootless Docker daemons (`modules/docker.nix`).
//!
//! One daemon per account, run by its homeless `docker-<account>` user; its
//! socket opens only for root, so lososd is the one caller. [`Engine`] is
//! what the rest of lososd asks; [`Daemon`] answers it over the socket.

mod account;
mod autolock;
mod call;
mod daemon;
mod engine;
mod hive;
mod leave;
mod lock;
mod lock_state;
pub mod mesh;
mod offer;
mod overlay;
mod promote;
mod prune;
mod retry;
mod swarm;
mod tend;
mod wake;

pub use account::Account;
pub use autolock::Unlocking;
pub use daemon::Daemon;
pub use engine::Engine;
pub use hive::HiveSwarm;
pub use lock::SwarmLock;
pub use lock_state::LockState;
pub use offer::{Offer, Step};
pub use retry::Retry;
pub use swarm::{Swarm, SwarmJoin, SwarmNode, SwarmStatus};
pub use tend::NodeWish;

#[cfg(test)]
mod tests;
