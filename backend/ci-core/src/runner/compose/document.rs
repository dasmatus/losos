//! The job's document: its container, and its services in that one's network.

use super::names::Names;
use super::service::Service;
use crate::runner::agent::Agent;
use crate::runner::sandbox::{Inside, Limits};
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use serde_json::{json, Map, Value};

/// The job's folders on the host.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(build)]
pub struct Mounts {
    workspace: String,
    temp: String,
    actions: String,
    home: String,
    /// The agent's, which only the job's own container sees.
    agent: String,
}

/// A job's containers, by the job's name.
#[derive(losos_fields::Fields)]
#[fields(get(name, limits), build)]
pub struct Project<'a> {
    name: &'a str,
    mounts: &'a Mounts,
    inside: &'a Inside,
    limits: &'a Limits,
    /// Whether the steps get the box's own store, for its node.
    store: bool,
}

/// What a workflow says about the containers: the image, and its
/// `container` and `services`.
#[derive(Clone, Copy, losos_fields::Fields)]
#[fields(get(services), build)]
pub struct JobSpec<'a> {
    image: &'a str,
    container: &'a Value,
    services: &'a Value,
}

impl Project<'_> {
    /// A Compose document whose strings Compose takes as they are.
    /// podman-compose fills in `$NAME` from its own environment, so an
    /// action's `$PWD` became the runner's folder and a secret holding `$`
    /// lost part of itself.
    #[must_use]
    pub fn literal(value: Value) -> Value {
        match value {
            Value::String(text) => Value::String(text.replace('$', "$$")),
            Value::Array(list) => Value::Array(list.into_iter().map(Self::literal).collect()),
            Value::Object(map) => Value::Object(
                map.into_iter()
                    .map(|(key, value)| (key, Self::literal(value)))
                    .collect(),
            ),
            value => value,
        }
    }

    pub(super) fn volumes(&self) -> Vec<Value> {
        let mount = |host: &str, inside: &str| json!(format!("{host}:{inside}"));
        let mut volumes = vec![
            mount(&self.mounts.workspace, self.inside.workspace()),
            mount(&self.mounts.temp, self.inside.temp()),
            mount(&self.mounts.actions, self.inside.actions()),
            mount(&self.mounts.home, self.inside.home()),
        ];
        if self.store {
            // The box's own node, whatever the image has; no secret in it. An overlay:
            // the job's Nix builds land in a layer Podman drops, not the box's store.
            volumes.push(json!("/nix/store:/nix/store:O"));
        }
        volumes
    }

    /// The document of the job and its services; a service without an image
    /// is left out.
    pub fn job(&self, spec: &JobSpec<'_>, log: &mut dyn FnMut(&str)) -> Value {
        let services: Vec<(&String, &Value)> = spec
            .services
            .as_object()
            .into_iter()
            .flatten()
            .filter(|(_, service)| {
                service
                    .get("image")
                    .and_then(Value::as_str)
                    .is_some_and(|image| !image.is_empty())
            })
            .collect();
        let mut all = Map::new();
        all.insert("job".into(), self.job_container(spec, &services, log));
        for (name, service) in services {
            all.insert(Names::service_key(name), self.service(name, service, log));
        }
        json!({
            "name": self.name,
            "x-podman": { "in_pod": false },
            "services": all,
        })
    }

    fn job_container(
        &self,
        spec: &JobSpec<'_>,
        services: &[(&String, &Value)],
        log: &mut dyn FnMut(&str),
    ) -> Value {
        let mut job = Service::default();
        job.set("image", json!(spec.image));
        job.set("container_name", json!(Names::container(self.name, "job")));
        job.set(
            "entrypoint",
            json!(["/bin/sh", format!("{}/agent.sh", Agent::dir())]),
        );
        job.set("working_dir", json!(self.inside.workspace()));
        let mut volumes = self.volumes();
        volumes.push(json!(format!("{}:{}", self.mounts.agent, Agent::dir())));
        job.set("volumes", Value::Array(volumes));
        job.limit(self.limits);
        if !services.is_empty() {
            let hosts = services
                .iter()
                .map(|(name, _)| json!(format!("{name}:127.0.0.1")))
                .collect();
            job.set("extra_hosts", Value::Array(hosts));
        }
        job.set("environment", json!({ "HOME": self.inside.home() }));
        job.add_env(Service::env_of(spec.container.get("env")));
        job.add_options(spec.container, log);
        job.finish()
    }

    fn service(&self, name: &str, described: &Value, log: &mut dyn FnMut(&str)) -> Value {
        let mut service = Service::default();
        service.set("image", described["image"].clone());
        service.set("container_name", json!(Names::service(self.name, name)));
        service.set("network_mode", json!("service:job"));
        service.set("depends_on", json!(["job"]));
        service.set("mem_limit", json!("1g"));
        service.set("cpu_shares", json!(256));
        service.set("pids_limit", json!(2048));
        let env = Service::env_of(described.get("env"));
        if !env.is_empty() {
            service.add_env(env);
        }
        service.add_options(described, log);
        service.finish()
    }
}
