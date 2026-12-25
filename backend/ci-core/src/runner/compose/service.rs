//! One service of a Compose document, and the parts every one shares.

use crate::expr::Loose;
use crate::runner::options::Options;
use crate::runner::sandbox::Limits;
use alloc::string::String;
use serde_json::{json, Map, Value};

/// A service as it is put together, key by key.
#[derive(Default)]
pub(super) struct Service(Map<String, Value>);

impl Service {
    pub(super) fn set(&mut self, key: &str, value: Value) {
        self.0.insert(key.into(), value);
    }

    /// What a container that runs the job's own code may use of the box.
    pub(super) fn limit(&mut self, limits: &Limits) {
        self.set("mem_limit", json!(limits.memory()));
        self.set("cpus", json!(limits.cpus()));
        self.set("cpu_shares", json!(256));
        self.set("pids_limit", json!(8192));
    }

    /// A workflow's `env:` map as compose's.
    pub(super) fn env_of(env: Option<&Value>) -> Map<String, Value> {
        env.and_then(Value::as_object).map_or_default(|map| {
            map.iter()
                .map(|(name, value)| (name.clone(), json!(Loose::to_text(value))))
                .collect()
        })
    }

    /// Add `extra` to the environment.
    pub(super) fn add_env(&mut self, extra: Map<String, Value>) {
        let env = self
            .0
            .entry("environment")
            .or_insert_with(|| Value::Object(Map::new()));
        if let Some(env) = env.as_object_mut() {
            env.extend(extra);
        }
    }

    /// The `options:` of `described` that LosOS passes on.
    pub(super) fn add_options(&mut self, described: &Value, log: &mut dyn FnMut(&str)) {
        let Some(options) = described.get("options").and_then(Value::as_str) else {
            return;
        };
        for (key, value) in Options::compose(options, log) {
            if key == "environment" {
                if let Value::Object(env) = value {
                    self.add_env(env);
                }
            } else {
                self.0.insert(key, value);
            }
        }
    }

    pub(super) fn finish(self) -> Value {
        Value::Object(self.0)
    }
}
