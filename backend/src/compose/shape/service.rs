//! One service of a Compose file shaped for this box: the keys it keeps,
//! drops or rewrites, its mounts and its ports.

use super::super::{
    compose_mount, compose_port, environment, harden, labels::Labels, DROPPED, KEPT,
};
use super::Shaper;
use crate::apps::{refuse, Refusal};
use serde_json::{Map, Value};

impl Shaper<'_> {
    /// Shape the service `name`.
    pub(super) fn service(
        &mut self,
        name: &str,
        svc: Value,
    ) -> Result<Map<String, Value>, Refusal> {
        let Value::Object(svc) = svc else {
            return refuse(format!("The service {name} is not a map of settings."));
        };
        let mut shaped = Map::new();
        for (key, value) in svc {
            let k = key.as_str();
            if KEPT.contains(&k) {
                shaped.insert(key, value);
                continue;
            }
            if DROPPED.contains(&k) || k.starts_with("x-") {
                continue;
            }
            if let Some(kept) = self.setting(name, k, value)? {
                shaped.insert(key, kept);
            }
        }
        if !shaped.get("image").is_some_and(Value::is_string) {
            return refuse(format!(
                "The service {name} names no image. Apps here are not built on the box."
            ));
        }
        let labels = Labels::kept(name, shaped.remove("labels"), &self.ctx.release)?;
        shaped.insert("labels".into(), labels);
        harden(&mut shaped, self.ctx.run_as.uid(), &self.service_names);
        Ok(shaped)
    }

    /// One setting `k` of the service: what is kept of it, if anything.
    fn setting(&mut self, name: &str, k: &str, value: Value) -> Result<Option<Value>, Refusal> {
        match k {
            "network_mode" if value.as_str() == Some("host") => Ok(None),
            "restart" => {
                let ok = value.as_str().is_some_and(|r| {
                    matches!(r, "no" | "always" | "on-failure" | "unless-stopped")
                });
                if !ok {
                    return refuse(format!("The service {name} has a strange restart policy."));
                }
                Ok(Some(value))
            }
            "ports" | "expose" => {
                let Value::Array(list) = value else {
                    return refuse(format!("The service {name} lists its {k} strangely."));
                };
                for entry in &list {
                    if let Some(port) = compose_port(entry) {
                        self.ports.push((port, name.to_string()));
                    }
                }
                Ok(None)
            }
            "environment" => Ok(Some(environment(name, value)?)),
            "env_file" => self.env_files(name, value).map(Some),
            "tmpfs" | "labels" => Ok(Some(value)),
            "healthcheck" => Self::health(name, value).map(Some),
            "volumes" => {
                let Value::Array(list) = value else {
                    return refuse(format!("The service {name} lists its volumes strangely."));
                };
                let mut mounts = Vec::new();
                for entry in list {
                    let mount = compose_mount(
                        name,
                        &entry,
                        &self.named,
                        &self.root,
                        self.shipped_files,
                        &mut self.dirs,
                    )?;
                    if mount["type"] == "shipped" {
                        let rel = mount["source"].as_str().unwrap_or_default();
                        self.mounted.insert(rel.to_string());
                    }
                    mounts.push(mount);
                }
                Ok(Some(Value::Array(mounts)))
            }
            "secrets" | "configs" => self.shares(name, k, value).map(Some),
            _ => refuse(format!(
                "The service {name} asks for {k}, which apps on this box cannot have."
            )),
        }
    }

    /// The check that says whether a service works, in the keys a stack has.
    fn health(name: &str, value: Value) -> Result<Value, Refusal> {
        let Value::Object(mut check) = value else {
            return refuse(format!("The service {name} has a strange health check."));
        };
        check.retain(|key, value| {
            !value.is_null()
                && matches!(
                    key.as_str(),
                    "test"
                        | "interval"
                        | "timeout"
                        | "retries"
                        | "start_period"
                        | "start_interval"
                        | "disable"
                )
        });
        Ok(Value::Object(check))
    }
}
