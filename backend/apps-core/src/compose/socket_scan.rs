//! Reading a Compose file for any way to reach a container engine's
//! socket, before anything else in it is looked at. A container that can
//! open the Docker, Podman or containerd socket can start a container of
//! its own with the whole box mounted, so none may name one: not in a
//! volume, a bind, an environment value, a label or a command line.

use crate::apps::Refusal;
use alloc::{format, string::String};
use serde_json::Value;

/// The parts of a path or address that lead to a container engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Engine {
    DockerSocket,
    PodmanSocket,
    ContainerdSocket,
    DockerRun,
    PodmanRun,
    ContainerdRun,
    LososDocker,
    RancherRun,
    DockerDaemonPort,
    DockerTlsPort,
}

impl Engine {
    /// Every engine, in the order the scan tries them.
    fn all() -> [Self; 10] {
        [
            Self::DockerSocket,
            Self::PodmanSocket,
            Self::ContainerdSocket,
            Self::DockerRun,
            Self::PodmanRun,
            Self::ContainerdRun,
            Self::LososDocker,
            Self::RancherRun,
            Self::DockerDaemonPort,
            Self::DockerTlsPort,
        ]
    }

    /// The lowercase text that marks it.
    fn needle(self) -> &'static str {
        match self {
            Self::DockerSocket => "docker.sock",
            Self::PodmanSocket => "podman.sock",
            Self::ContainerdSocket => "containerd.sock",
            Self::DockerRun => "/run/docker",
            Self::PodmanRun => "/run/podman",
            Self::ContainerdRun => "/run/containerd",
            Self::LososDocker => "/run/losos-docker",
            Self::RancherRun => "/run/k3s",
            Self::DockerDaemonPort => ":2375",
            Self::DockerTlsPort => ":2376",
        }
    }
}

/// The environment names a container engine's client reads its address from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AddressName {
    Docker,
    Container,
    Podman,
}

impl AddressName {
    fn all() -> [Self; 3] {
        [Self::Docker, Self::Container, Self::Podman]
    }

    fn name(self) -> &'static str {
        match self {
            Self::Docker => "DOCKER_HOST",
            Self::Container => "CONTAINER_HOST",
            Self::Podman => "PODMAN_HOST",
        }
    }

    /// `KEY` or `KEY=value`, as a map key or a list entry names it.
    fn named_by(text: &str) -> Option<Self> {
        let key = text.split_once('=').map_or(text, |(key, _)| key).trim();
        Self::all()
            .into_iter()
            .find(|address| address.name().eq_ignore_ascii_case(key))
    }
}

/// A whole Compose document, scanned for a way to a container engine.
#[derive(losos_fields::Fields)]
#[fields(names(value), new)]
pub struct SocketScan<'a>(&'a Value);

impl SocketScan<'_> {
    /// Refuse a document that names an engine's socket, run folder or daemon
    /// port, or sets the address its client would dial, at any depth.
    ///
    /// # Errors
    /// A [`Refusal`] naming where the document reaches for the engine.
    pub fn check(&self) -> Result<(), Refusal> {
        Self::walk(self.0, "the compose file")
    }

    fn walk(value: &Value, at: &str) -> Result<(), Refusal> {
        match value {
            Value::String(text) => Self::text(text, at),
            Value::Array(list) => list.iter().try_for_each(|one| Self::walk(one, at)),
            Value::Object(map) => map.iter().try_for_each(|(key, inner)| {
                Self::text(key, at)?;
                Self::walk(inner, &Self::place(at, key))
            }),
            _ => Ok(()),
        }
    }

    /// Where a key sits, for the sentence a refusal says.
    fn place(at: &str, key: &str) -> String {
        if at == "the compose file" {
            format!("{key} in the compose file")
        } else {
            format!("{key} under {at}")
        }
    }

    fn text(text: &str, at: &str) -> Result<(), Refusal> {
        if let Some(name) = AddressName::named_by(text) {
            return Refusal::because(format!(
                "{at} sets {}, the address of a container engine. Apps on this box \
                 cannot reach one.",
                name.name()
            ));
        }
        let lower = text.to_ascii_lowercase();
        match Engine::all()
            .into_iter()
            .find(|engine| lower.contains(engine.needle()))
        {
            Some(engine) => Refusal::because(format!(
                "{at} names {}, a way into a container engine. Apps on this box cannot \
                 reach one.",
                engine.needle()
            )),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests;
