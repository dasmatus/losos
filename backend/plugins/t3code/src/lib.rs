//! The T3 Code machine (`modules/t3code.nix`).
//!
//! It is a virtual machine in a container on the mesh's Docker, and runs the
//! agents of the T3 Code on the box's edge. The plugin says how it stands and
//! deletes the disk it leaves once T3 Code is off.
#![no_std]

extern crate alloc;

mod clean;
mod console;
mod docker;
mod engine;
#[cfg(test)]
mod fake;
mod frames;
mod runner;
mod settings;

pub use clean::Clean;
pub use console::Console;
pub use docker::{Docker, Fault, Life, Tail};
pub use engine::Engine;
pub use frames::Frames;
pub use runner::{Refused, Runner};
pub use settings::{Blocked, Settings};

use alloc::{format, string::String, vec::Vec};
use losos_plugin::{Config, Log, Plugin, Request, Response};
use serde_json::json;

pub struct T3CodePlugin;

impl T3CodePlugin {
    fn runner() -> Runner<Engine> {
        let enabled = Config::get("enabled");
        let blocked = Config::get("blocked");
        Runner::new(
            Settings::read(enabled.as_deref(), blocked.as_deref()),
            Engine,
        )
    }

    fn remove() -> Response {
        match Self::runner().remove() {
            Ok(()) => Response::ok(&json!({ "removed": true })),
            Err(refused) => {
                if let Refused::Docker(why) = &refused {
                    Log::warn(&format!("the disk was not deleted: {why}"));
                }
                Response::error(refused.status(), refused.message())
            }
        }
    }
}

impl Plugin for T3CodePlugin {
    fn handle(req: Request) -> Response {
        match (req.method.as_str(), req.route.as_str()) {
            ("GET", "/api/t3code") => Response::ok(&Self::runner().report()),
            ("POST", "/api/t3code/remove") => Self::remove(),
            _ => Response::error(404, "not found"),
        }
    }
}

losos_plugin::export!(T3CodePlugin);
