//! One service of a Compose file shaped for this box: the keys it keeps,
//! drops or rewrites, its mounts and its ports.

use super::super::{
    compose_mount, compose_port, environment, harden, relative, shipped, DROPPED, KEPT,
};
use super::Shaper;
use crate::apps::{refuse, Refusal};
use serde_json::{json, Map, Value};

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
        let mut file_mounts = Vec::new();
        for (key, value) in svc {
            let k = key.as_str();
            if KEPT.contains(&k) {
                shaped.insert(key, value);
                continue;
            }
            if DROPPED.contains(&k) || k.starts_with("x-") {
                continue;
            }
            if let Some(kept) = self.setting(name, k, value, &mut file_mounts)? {
                shaped.insert(key, kept);
            }
        }
        if !file_mounts.is_empty() {
            let mounts = shaped.entry("volumes").or_insert_with(|| json!([]));
            if let Value::Array(m) = mounts {
                m.extend(file_mounts);
            }
        }
        if !shaped.get("image").is_some_and(Value::is_string) {
            return refuse(format!(
                "The service {name} names no image. Apps here are not built on the box."
            ));
        }
        shaped
            .entry("restart")
            .or_insert_with(|| json!("unless-stopped"));
        harden(&mut shaped, self.ctx.run_as.uid(), &self.service_names);
        Ok(shaped)
    }

    /// One setting `k` of the service: what is kept of it, if anything.
    fn setting(
        &mut self,
        name: &str,
        k: &str,
        value: Value,
        file_mounts: &mut Vec<Value>,
    ) -> Result<Option<Value>, Refusal> {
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
                        self.ports.push((port, Some(name.to_string())));
                    }
                }
                Ok(None)
            }
            "environment" => Ok(Some(environment(name, value)?)),
            "env_file" => self.env_files(name, value).map(Some),
            "tmpfs" => Ok(Some(value)),
            "volumes" => {
                let Value::Array(list) = value else {
                    return refuse(format!("The service {name} lists its volumes strangely."));
                };
                let mut mounts = Vec::new();
                for entry in list {
                    mounts.push(compose_mount(
                        name,
                        &entry,
                        &self.named,
                        &self.root,
                        &self.files_root,
                        self.shipped_files,
                        &mut self.dirs,
                    )?);
                }
                Ok(Some(Value::Array(mounts)))
            }
            "secrets" | "configs" => {
                file_mounts.extend(self.shares(name, k, value)?);
                Ok(None)
            }
            _ => refuse(format!(
                "The service {name} asks for {k}, which apps on this box cannot have."
            )),
        }
    }

    /// The settings files a service reads, each one the app ships.
    fn env_files(&self, name: &str, value: Value) -> Result<Value, Refusal> {
        let list = match value {
            Value::Array(l) => l,
            one => vec![one],
        };
        let mut paths = Vec::new();
        for entry in list {
            let raw = match &entry {
                Value::String(s) => Some(s.as_str()),
                Value::Object(m) => m.get("path").and_then(Value::as_str),
                _ => None,
            };
            match raw.and_then(relative) {
                Some(f) if !f.is_empty() && shipped(&f, self.shipped_files) => {
                    paths.push(json!(format!("{}/{f}", self.files_root)));
                }
                _ => {
                    return refuse(format!(
                        "The service {name} reads settings from a file the app does not ship."
                    ))
                }
            }
        }
        Ok(Value::Array(paths))
    }

    /// The read-only mounts of the secrets or configs (`k`) a service asks for.
    fn shares(&self, name: &str, k: &str, value: Value) -> Result<Vec<Value>, Refusal> {
        let Value::Array(list) = value else {
            return refuse(format!("The service {name} lists its {k} strangely."));
        };
        let mut mounts = Vec::new();
        for entry in list {
            let (source, target) = match &entry {
                Value::String(s) => (s.clone(), None),
                Value::Object(m) => (
                    m.get("source")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                    m.get("target").and_then(Value::as_str).map(str::to_string),
                ),
                _ => (String::new(), None),
            };
            let Some(path) = self.shared_files.get(&(k.to_string(), source.clone())) else {
                return refuse(format!(
                    "The service {name} asks for the {} {source}, which the compose file does not define.",
                    &k[..k.len() - 1]
                ));
            };
            let target = target.unwrap_or_else(|| {
                if k == "secrets" {
                    format!("/run/secrets/{source}")
                } else {
                    format!("/{source}")
                }
            });
            let target = if target.starts_with('/') {
                target
            } else {
                format!("/run/secrets/{target}")
            };
            mounts.push(json!({
                "type": "bind", "source": path, "target": target, "read_only": true,
            }));
        }
        Ok(mounts)
    }
}
