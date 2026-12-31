//! Mason for a box: language servers from the registry the editor plugin of
//! that name uses (<https://mason-registry.dev>), checked and kept here for
//! the browser, which runs them. The box never runs one. Most of the registry
//! is programs for Linux, macOS and Windows; `Server` holds the ones that a
//! browser can run.
#![no_std]

extern crate alloc;

mod download;
mod listing;
mod registry;
mod server;
mod shelf;
mod work;
mod zip;

pub use download::Download;
pub use listing::Listing;
pub use registry::{Package, Registry};
pub use server::Server;
pub use shelf::{Kept, Shelf};
pub use work::Work;
pub use zip::Zip;

use alloc::{string::String, vec::Vec};
use losos_plugin::{Plugin, Request, Response};

pub struct MasonPlugin;

impl Plugin for MasonPlugin {
    fn handle(req: Request) -> Response {
        match (req.method.as_str(), req.route.as_str()) {
            ("GET", "/api/mason/servers") => Listing::answer(),
            ("POST", "/api/mason/servers/{name}/install") => {
                Work::ask(req.param("name").unwrap_or_default())
            }
            _ => Response::error(404, "not found"),
        }
    }

    fn tick(timer: &str) {
        match timer {
            "start" => Work::resume(),
            _ => Work::update(),
        }
    }

    fn run(_kind: &str, input: &[u8]) {
        if let Some(server) = core::str::from_utf8(input).ok().and_then(Server::read) {
            Work::install(server);
        }
    }
}

losos_plugin::export!(MasonPlugin);
