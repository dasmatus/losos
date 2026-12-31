//! One service of an app as a service of its stack.

use super::super::EnvFile;
use super::{AppFolder, Shipped};
use crate::apps::Refusal;
use alloc::{
    collections::BTreeSet,
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use serde_json::{json, Map, Value};

/// A shaped service, and where it is going.
#[derive(losos_fields::Fields)]
#[fields(build)]
pub(super) struct Service<'a> {
    name: &'a str,
    shaped: &'a Value,
    uid: u32,
    /// It runs as a user the file or the image names, not as `uid`.
    own_user: bool,
    /// The folder the app's mounted files are laid out in.
    files: &'a str,
    /// It holds a port of the box.
    listens: bool,
}

impl Service<'_> {
    /// The app's files a shaped service mounts.
    pub(super) fn mounted(shaped: &Value) -> BTreeSet<String> {
        let mounts = shaped["volumes"].as_array().into_iter().flatten();
        mounts
            .filter(|mount| mount["type"] == "shipped")
            .filter_map(|mount| mount["source"].as_str().map(str::to_string))
            .collect()
    }

    /// The service in the form a stack file takes.
    pub(super) fn stacked<Folder: AppFolder>(
        &self,
        shipped: &Shipped<Folder>,
    ) -> Result<Value, Refusal> {
        let mut service = Map::new();
        for key in [
            "image",
            "command",
            "entrypoint",
            "working_dir",
            "read_only",
            "healthcheck",
            "stop_signal",
            "stop_grace_period",
            "init",
            "labels",
            "stdin_open",
            "tty",
            "user",
            "cap_drop",
            "extra_hosts",
        ] {
            if let Some(value) = self.shaped.get(key).filter(|value| !value.is_null()) {
                service.insert(key.into(), value.clone());
            }
        }
        service.insert("networks".into(), json!(["host"]));
        service.insert("environment".into(), self.environment(shipped)?);
        let mounts = self.mounts()?;
        let keeps = mounts.iter().any(Self::is_kept);
        service.insert("volumes".into(), Value::Array(mounts));
        let secret = if self.own_user { 0o444 } else { 0o400 };
        for (kind, mode) in [("secrets", secret), ("configs", 0o444)] {
            let shares: Vec<Value> = self.list(kind).map(|one| self.share(one, mode)).collect();
            if !shares.is_empty() {
                service.insert(kind.into(), Value::Array(shares));
            }
        }
        service.insert("deploy".into(), self.deploy(keeps));
        Ok(Value::Object(service))
    }

    fn list(&self, key: &str) -> impl Iterator<Item = &Value> {
        self.shaped[key].as_array().into_iter().flatten()
    }

    /// The settings files first, then the service's own settings over them.
    fn environment<Folder: AppFolder>(&self, shipped: &Shipped<Folder>) -> Result<Value, Refusal> {
        let mut all = Map::new();
        for file in self.list("env_file") {
            let bytes = shipped.read(file.as_str().unwrap_or_default())?;
            for (key, value) in EnvFile::parse(&String::from_utf8_lossy(&bytes)) {
                all.insert(key, json!(value));
            }
        }
        for (key, value) in self.shaped["environment"].as_object().into_iter().flatten() {
            all.insert(key.clone(), value.clone());
        }
        Ok(Value::Object(all))
    }

    fn share(&self, one: &Value, mode: u32) -> Value {
        json!({
            "source": one["source"],
            "target": one["target"],
            "uid": self.uid.to_string(),
            "gid": self.uid.to_string(),
            "mode": mode,
        })
    }

    /// The mounts, with the app's own files at their place on the box and
    /// `tmpfs` and `shm_size`, which a stack has no keys for, among them.
    fn mounts(&self) -> Result<Vec<Value>, Refusal> {
        let mut mounts = Vec::new();
        for mount in self.list("volumes") {
            let mut mount = mount.clone();
            if mount["type"] == "shipped" {
                let rel = mount["source"].as_str().unwrap_or_default();
                let path = format!("{}/{rel}", self.files);
                mount["type"] = json!("bind");
                mount["source"] = json!(path.trim_end_matches('/'));
            }
            mounts.push(mount);
        }
        let scratch = match &self.shaped["tmpfs"] {
            Value::String(one) => vec![one.as_str()],
            Value::Array(list) => list.iter().filter_map(Value::as_str).collect(),
            _ => Vec::new(),
        };
        for entry in scratch {
            let target = entry.split(':').next().unwrap_or_default();
            if !target.starts_with('/') {
                return Refusal::because(format!(
                    "The service {} keeps a folder in memory at a strange place ({entry}).",
                    self.name
                ));
            }
            mounts.push(json!({ "type": "tmpfs", "target": target }));
        }
        if let Some(size) = self.shaped.get("shm_size") {
            let Some(bytes) = Self::bytes(size) else {
                return Refusal::because(format!(
                    "The service {} asks for shared memory of a strange size ({size}).",
                    self.name
                ));
            };
            mounts.push(json!({
                "type": "tmpfs", "target": "/dev/shm", "tmpfs": { "size": bytes },
            }));
        }
        Ok(mounts)
    }

    /// A Compose size: bytes, or a number with `b`, `k`, `m` or `g`.
    fn bytes(size: &Value) -> Option<u64> {
        if let Some(bytes) = size.as_u64() {
            return Some(bytes);
        }
        let text = size.as_str()?.trim().to_ascii_lowercase();
        let digits = text.trim_end_matches(|letter: char| !letter.is_ascii_digit());
        let shift = match text[digits.len()..].trim() {
            "" | "b" => 0,
            "k" | "kb" => 10,
            "m" | "mb" => 20,
            "g" | "gb" => 30,
            _ => return None,
        };
        digits.parse::<u64>().ok()?.checked_mul(1 << shift)
    }

    /// Something two copies of the service must not write at once.
    fn is_kept(mount: &Value) -> bool {
        mount["type"] == "bind" && mount["read_only"] != true
    }

    /// How Swarm runs and replaces it. A service with a port or data of its
    /// own stops first, because on the host's network the new copy could not
    /// take the port; the rest start first and leave no gap.
    fn deploy(&self, keeps: bool) -> Value {
        let order = if self.listens || keeps {
            "stop-first"
        } else {
            "start-first"
        };
        let condition = match self.shaped["restart"].as_str() {
            Some("no") => "none",
            Some("on-failure") => "on-failure",
            _ => "any",
        };
        json!({
            "replicas": 1,
            "restart_policy": { "condition": condition, "delay": "5s" },
            "update_config": {
                "order": order, "failure_action": "rollback", "monitor": "15s",
            },
            "rollback_config": { "order": order, "monitor": "5s" },
        })
    }
}
