//! The files an app ships for its services: secrets, configs and settings
//! files. Swarm keeps what they hold; none is mounted from the disk.

use super::super::shipped_path::ShippedPath;
use super::Shaper;
use crate::apps::Refusal;
use alloc::{
    collections::BTreeMap,
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use serde_json::{json, Map, Value};

impl Shaper<'_> {
    /// Secrets and configs: files the app shipped, which Swarm keeps.
    pub(super) fn shipped_shares(
        &self,
        top: &Map<String, Value>,
    ) -> Result<BTreeMap<String, BTreeMap<String, String>>, Refusal> {
        let mut shares = BTreeMap::new();
        for kind in ["secrets", "configs"] {
            let mut files = BTreeMap::new();
            for (name, def) in top
                .get(kind)
                .and_then(Value::as_object)
                .into_iter()
                .flatten()
            {
                let file = def
                    .get("file")
                    .and_then(Value::as_str)
                    .and_then(ShippedPath::relative);
                match file {
                    Some(file) if self.shipped_files.contains(&file) => {
                        files.insert(name.clone(), file);
                    }
                    _ => {
                        return Refusal::because(format!(
                            "The {} {name} must be a file the app ships beside its compose file.",
                            kind.trim_end_matches('s')
                        ))
                    }
                }
            }
            shares.insert(kind.to_string(), files);
        }
        Ok(shares)
    }

    /// The settings files a service reads, each one the app ships.
    pub(super) fn env_files(&self, name: &str, value: Value) -> Result<Value, Refusal> {
        let list = match value {
            Value::Array(list) => list,
            one => vec![one],
        };
        let mut paths = Vec::new();
        for entry in list {
            let raw = match &entry {
                Value::String(path) => Some(path.as_str()),
                Value::Object(fields) => fields.get("path").and_then(Value::as_str),
                _ => None,
            };
            match raw.and_then(ShippedPath::relative) {
                Some(file) if self.shipped_files.contains(&file) => paths.push(json!(file)),
                _ => {
                    return Refusal::because(format!(
                        "The service {name} reads settings from a file the app does not ship."
                    ))
                }
            }
        }
        Ok(Value::Array(paths))
    }

    /// The secrets or configs (`kind`) a service asks for, and where each goes.
    pub(super) fn shares(&self, name: &str, kind: &str, value: Value) -> Result<Value, Refusal> {
        let Value::Array(list) = value else {
            return Refusal::because(format!("The service {name} lists its {kind} strangely."));
        };
        let mut shares = Vec::new();
        for entry in list {
            let (source, target) = match &entry {
                Value::String(source) => (source.clone(), None),
                Value::Object(fields) => (
                    fields
                        .get("source")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                    fields
                        .get("target")
                        .and_then(Value::as_str)
                        .map(str::to_string),
                ),
                _ => (String::new(), None),
            };
            if !self.shared_files[kind].contains_key(&source) {
                return Refusal::because(format!(
                    "The service {name} asks for the {} {source}, which the compose file does not define.",
                    &kind[..kind.len() - 1]
                ));
            }
            let target = target.unwrap_or_else(|| {
                if kind == "secrets" {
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
            shares.push(json!({ "source": source, "target": target }));
        }
        Ok(Value::Array(shares))
    }
}
