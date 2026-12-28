//! The mesh's Docker, asked over its socket.

use crate::{Docker, Fault, Frames, Life, Tail};
use alloc::format;
use alloc::string::ToString;
use losos_plugin::{http, Config};

/// The daemon the machine runs on (`modules/docker.nix`).
#[derive(Debug, Clone, Copy)]
pub struct Engine;

impl Engine {
    /// Send one request.
    fn ask(method: &str, path: &str, most: u64) -> Result<http::Response, Fault> {
        let dir = Config::get_or("docker", "/run/losos-docker");
        let answer = http::Request::new(method, &format!("unix:{dir}/mesh/docker.sock{path}"))
            .timeout_ms(5_000)
            .fetch(most)
            .map_err(|error| Fault::Silent(error.to_string()))?;
        match answer.status {
            200..=299 => Ok(answer),
            404 => Err(Fault::Missing),
            409 => Err(Fault::Busy),
            status => Err(Fault::Silent(format!("Docker answered {status}"))),
        }
    }

    fn delete(path: &str) -> Result<(), Fault> {
        Self::ask("DELETE", path, 64 << 10).map(drop)
    }
}

impl Docker for Engine {
    fn life(&self) -> Result<Life, Fault> {
        let answer = Self::ask("GET", "/containers/t3code/json", 1 << 20)?;
        let wrong = || Fault::Silent("Docker's answer names no state".to_string());
        answer
            .json()
            .as_ref()
            .and_then(Life::parse)
            .ok_or_else(wrong)
    }

    fn has_disk(&self) -> Result<bool, Fault> {
        match Self::ask("GET", "/volumes/t3code", 64 << 10) {
            Ok(_) => Ok(true),
            Err(Fault::Missing) => Ok(false),
            Err(fault) => Err(fault),
        }
    }

    fn log(&self, tail: Tail) -> Result<Frames, Fault> {
        let lines = match tail {
            Tail::End => "400",
            Tail::Whole => "all",
        };
        let path = format!("/containers/t3code/logs?stdout=1&stderr=1&tail={lines}");
        Ok(Frames::parse(&Self::ask("GET", &path, 4 << 20)?.body))
    }

    fn remove_container(&self) -> Result<(), Fault> {
        Self::delete("/containers/t3code")
    }

    fn remove_disk(&self) -> Result<(), Fault> {
        Self::delete("/volumes/t3code")
    }
}
