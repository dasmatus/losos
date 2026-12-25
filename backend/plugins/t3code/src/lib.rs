//! The T3 Code runner (`modules/t3code.nix`).
//!
//! Each copy is a virtual machine in a container on the mesh's Docker. The
//! plugin reads from a copy's console the code a person signs it in with, and
//! deletes the disk of a copy the box no longer runs.
#![no_std]

extern crate alloc;

use alloc::{string::String, vec::Vec};

mod clean;
mod code;
mod console;
mod docker;
mod engine;
#[cfg(test)]
mod fake;
mod frames;
mod number;
mod runner;
mod settings;

pub use clean::Clean;
pub use code::Code;
pub use console::Console;
pub use docker::{Container, Docker, Fault, Life, Tail};
pub use engine::Engine;
pub use frames::Frames;
pub use number::Number;
pub use runner::{Refused, Runner};
pub use settings::{Blocked, Settings};

use losos_plugin::{Config, Log, Plugin, Request, Response};
use serde_json::json;

pub struct T3CodePlugin;

impl T3CodePlugin {
    fn runner() -> Runner<Engine> {
        let settings = Settings::read(
            Config::get("machines").as_deref(),
            Config::get("blocked").as_deref(),
        );
        Runner::new(settings, Engine)
    }

    fn remove(req: &Request) -> Response {
        let Some(number) = Number::from_body(&req.json_value()) else {
            return Response::error(400, "a copy's number is needed");
        };
        match Self::runner().remove(number) {
            Ok(()) => Response::ok(&json!({ "removed": number })),
            Err(refused) => {
                if let Refused::Docker(why) = &refused {
                    Log::warn(&alloc::format!("disk {number} was not deleted: {why}"));
                }
                Response::error(refused.status(), refused.message())
            }
        }
    }
}

impl Plugin for T3CodePlugin {
    fn handle(req: Request) -> Response {
        match (req.method.as_str(), req.route.as_str()) {
            // It holds a sign-in code, so no cache keeps it.
            ("GET", "/api/t3code") => {
                Response::ok(&Self::runner().report()).header("cache-control", "no-store")
            }
            ("POST", "/api/t3code/remove") => Self::remove(&req),
            _ => Response::error(404, "not found"),
        }
    }
}

losos_plugin::export!(T3CodePlugin);
