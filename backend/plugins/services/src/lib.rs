//! What runs on the box and how it is doing: the owner's apps and the
//! store's services, each a stack on its account's Docker
//! (`modules/stacks.nix`). A row says the state it is in now and the LAN
//! port of its page. No setting of a service is in the answer.
#![no_std]

extern crate alloc;

mod deploy;
mod deployed;
mod engine;
mod listing;
mod sources;
mod stack;

pub use deploy::{Deploy, Phase};
pub use deployed::{Deployed, Kind};
pub use engine::{Docker, Engine};
pub use listing::Listing;
pub use sources::Sources;
pub use stack::{Stack, Stacks};

use alloc::{string::String, vec::Vec};
use losos_plugin::{Plugin, Request, Response};

pub struct ServicesPlugin;

impl Plugin for ServicesPlugin {
    fn handle(req: Request) -> Response {
        match (req.method.as_str(), req.route.as_str()) {
            ("GET", "/api/services") => match Sources::read(req.caller) {
                Ok(found) => Response::ok(&Listing::of(&found, &Engine).json()),
                Err(why) => why,
            },
            _ => Response::error(404, "not found"),
        }
    }
}

losos_plugin::export!(ServicesPlugin);

#[cfg(test)]
mod tests;
