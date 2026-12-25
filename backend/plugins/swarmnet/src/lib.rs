//! Swarm networking on rootless Docker (`modules/docker/swarm-net.nix`).
//!
//! What Swarm sends between boxes goes through a `WireGuard` device. The plugin
//! asks each Docker every few seconds which boxes its overlays reach, fetches
//! their keys and writes the peers for `losos-swarm-net@<account>`.
#![no_std]

extern crate alloc;

use alloc::{string::String, vec::Vec};

mod account;
mod engine;
mod key;
mod network;
mod peers;
mod shown;
mod store;
mod sync;
mod turn;

pub use account::Account;
pub use engine::Engine;
pub use key::Key;
pub use network::Network;
pub use peers::{Peer, Peers};
pub use shown::Shown;
pub use store::Store;
pub use sync::Sync;
pub use turn::Turn;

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
