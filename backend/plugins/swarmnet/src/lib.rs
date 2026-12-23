//! Swarm networking on rootless Docker (`modules/docker/swarm-net.nix`).
//!
//! The kernel refuses a rootless daemon IPVS, so the plugin asks each Docker
//! for its services every few seconds and writes the same balancing as nftables
//! rules, plus the peers of the data path, for `losos-swarm-net@<account>`.

mod account;
mod balancer;
mod engine;
mod key;
mod network;
mod peers;
mod store;
mod sync;

pub use account::Account;
pub use balancer::Balancer;
pub use engine::Engine;
pub use key::Key;
pub use network::{Network, Service};
pub use peers::{Peer, Peers};
pub use store::Store;
pub use sync::Sync;

use losos_plugin::{Plugin, Request, Response};

pub struct SwarmNetPlugin;

impl Plugin for SwarmNetPlugin {
    fn handle(req: Request) -> Response {
        match (req.method.as_str(), req.route.as_str()) {
            ("GET", "/api/swarm/net") => Response::ok(&Sync::report()),
            _ => Response::error(404, "not found"),
        }
    }

    fn tick(timer: &str) {
        if matches!(timer, "start" | "sync") {
            Sync::all();
        }
    }
}

losos_plugin::export!(SwarmNetPlugin);
