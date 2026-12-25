//! The mesh's Docker, asked over its socket.

use crate::{Container, Docker, Fault, Frames, Number, Tail};
use alloc::string::ToString;
use alloc::{format, vec::Vec};
use losos_plugin::{http, Config};
use serde_json::Value;

/// The daemon every copy runs on (`modules/docker.nix`).
#[derive(Debug, Clone, Copy)]
pub struct Engine;

impl Engine {
    /// Send one request, its path made of fixed text and a [`Number`].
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

    fn list(path: &str) -> Result<Value, Fault> {
        let answer = Self::ask("GET", path, 1 << 20)?;
        let wrong = || Fault::Silent("Docker's answer is not JSON".to_string());
        answer.json().ok_or_else(wrong)
    }

    fn delete(path: &str) -> Result<(), Fault> {
        Self::ask("DELETE", path, 64 << 10).map(drop)
    }
}

impl Docker for Engine {
    fn containers(&self) -> Result<Vec<Container>, Fault> {
        // filters={"label":["losos.t3code"]}
        let path = "/containers/json?all=1&filters=%7B%22label%22%3A%5B%22losos.t3code%22%5D%7D";
        let listed = Self::list(path)?;
        let seen = listed.as_array().into_iter().flatten();
        Ok(seen.filter_map(Container::parse).collect())
    }

    fn volumes(&self) -> Result<Vec<Number>, Fault> {
        let path = "/volumes?filters=%7B%22label%22%3A%5B%22losos.t3code%22%5D%7D";
        let listed = Self::list(path)?;
        let seen = listed["Volumes"].as_array().into_iter().flatten();
        Ok(seen.filter_map(Number::of_volume).collect())
    }

    fn log(&self, number: Number, tail: Tail) -> Result<Frames, Fault> {
        let lines = match tail {
            Tail::End => "400",
            Tail::Whole => "all",
        };
        let name = number.name();
        let path = format!("/containers/{name}/logs?stdout=1&stderr=1&tail={lines}");
        Ok(Frames::parse(&Self::ask("GET", &path, 4 << 20)?.body))
    }

    fn remove_container(&self, number: Number) -> Result<(), Fault> {
        Self::delete(&format!("/containers/{}", number.name()))
    }

    fn remove_volume(&self, number: Number) -> Result<(), Fault> {
        Self::delete(&format!("/volumes/{}", number.name()))
    }
}
