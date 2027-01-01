//! An account's Docker, asked over its socket.

use crate::Stacks;
use alloc::format;
use losos_plugin::{http, Config, Log};
use serde_json::Value;

/// What answers for an account's stacks.
pub trait Docker {
    /// The stacks of `account`, or `None` when its Docker does not answer.
    fn stacks(&self, account: &str) -> Option<Stacks>;
}

/// The account's own rootless daemon (`modules/docker.nix`).
#[derive(Debug, Clone, Copy)]
pub struct Engine;

impl Engine {
    fn ask(account: &str, path: &str) -> Option<Value> {
        let dir = Config::get_or("docker", "/run/losos-docker");
        let url = format!("unix:{dir}/{account}/docker.sock{path}");
        match http::Request::get(&url).timeout_ms(5_000).fetch(8 << 20) {
            Ok(answer) if answer.is_success() => answer.json(),
            Ok(answer) => {
                Log::warn(&format!("{account}: Docker answered {}", answer.status));
                None
            }
            Err(error) => {
                Log::warn(&format!("{account}: Docker did not answer: {error}"));
                None
            }
        }
    }
}

impl Docker for Engine {
    fn stacks(&self, account: &str) -> Option<Stacks> {
        let services = Self::ask(account, "/services?status=true")?;
        let tasks = Self::ask(account, "/tasks")?;
        Some(Stacks::parse(&services, &tasks))
    }
}
