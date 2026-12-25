//! A container action's document: one container in the job's network.

use super::document::Project;
use super::names::Names;
use super::service::Service;
use crate::runner::sandbox::Exec;
use alloc::format;
use alloc::string::String;
use serde_json::{json, Map, Value};

/// A Dockerfile action's image, built when it is run.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(build)]
pub struct Build {
    /// The name the image gets.
    tag: String,
    /// The action's folder on the host.
    context: String,
    dockerfile: String,
}

/// One run of an action's image.
#[derive(losos_fields::Fields)]
#[fields(build)]
pub struct ActionRun<'a> {
    /// The container's name.
    container: &'a str,
    image: &'a str,
    entrypoint: Option<&'a str>,
    /// How to build `image`, when it is not pulled.
    build: Option<&'a Build>,
    /// The file Podman writes the container's output to.
    log_file: &'a str,
}

impl Project<'_> {
    /// The document that runs `run` once with the job's folders.
    #[must_use]
    pub fn action(&self, run: &ActionRun<'_>, exec: &Exec<'_>) -> Value {
        let mut service = Service::default();
        service.set("image", json!(run.image));
        if let Some(build) = run.build.filter(|build| build.tag == run.image) {
            service.set(
                "build",
                json!({ "context": build.context, "dockerfile": build.dockerfile }),
            );
        }
        service.set("container_name", json!(run.container));
        let job = Names::container(self.name(), "job");
        service.set("network_mode", json!(format!("container:{job}")));
        if let Some(entrypoint) = run.entrypoint.filter(|program| !program.is_empty()) {
            service.set("entrypoint", json!([entrypoint]));
        }
        if !exec.argv().is_empty() {
            service.set("command", json!(exec.argv()));
        }
        service.set("working_dir", json!(exec.cwd()));
        // The image's own `$PATH` stands.
        let env: Map<String, Value> = exec
            .env()
            .iter()
            .filter(|(name, _)| name.as_str() != "PATH")
            .map(|(name, value)| (name.clone(), json!(value)))
            .collect();
        service.set("environment", Value::Object(env));
        service.set("volumes", Value::Array(self.volumes()));
        service.limit(self.limits());
        service.set(
            "logging",
            json!({ "driver": "k8s-file", "options": { "path": run.log_file } }),
        );
        json!({
            "name": run.container,
            "x-podman": { "in_pod": false },
            "services": { "action": service.finish() },
        })
    }
}
