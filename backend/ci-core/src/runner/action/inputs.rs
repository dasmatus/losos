//! An action's inputs and the environment they become.

use crate::expr::{Loose, Scope};
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde_json::{json, Map, Value};

/// What a step gives an action, by input name.
pub struct Inputs;

impl Inputs {
    /// `INPUT_<NAME>`, as GitHub names an input's variable.
    #[must_use]
    pub fn variable(name: &str) -> String {
        format!("INPUT_{}", name.replace(' ', "_").to_ascii_uppercase())
    }

    /// What `with` says, else the action's defaults, and the required ones
    /// nobody gave.
    #[must_use]
    pub fn collect(
        manifest: &Value,
        with: &Map<String, Value>,
        scope: &Scope<'_>,
    ) -> (Map<String, Value>, Vec<String>) {
        let mut inputs = Map::new();
        let mut missing = Vec::new();
        let declared = manifest.get("inputs").and_then(Value::as_object);
        for (name, input) in declared.into_iter().flatten() {
            let value = match (with.get(name), input.get("default")) {
                (Some(given), _) => Loose::to_text(given),
                (None, Some(default)) => scope
                    .interpolate(&Loose::to_text(default))
                    .unwrap_or_default(),
                (None, None) => {
                    if input.get("required").is_some_and(Loose::truthy) {
                        missing.push(name.clone());
                    }
                    String::new()
                }
            };
            inputs.insert(name.clone(), json!(value));
        }
        for (name, value) in with {
            inputs
                .entry(name.clone())
                .or_insert_with(|| json!(Loose::to_text(value)));
        }
        (inputs, missing)
    }

    /// The step's environment with the inputs and `GITHUB_ACTION_*`.
    #[must_use]
    pub fn env(
        uses: &str,
        inside_dir: &str,
        inputs: &Map<String, Value>,
        env: &BTreeMap<String, String>,
    ) -> BTreeMap<String, String> {
        let mut env = env.clone();
        for (name, value) in inputs {
            env.insert(Self::variable(name), Loose::to_text(value));
        }
        let mut parts = uses.split('@');
        let mut part = || parts.next().unwrap_or("").to_string();
        env.insert("GITHUB_ACTION_PATH".into(), inside_dir.to_string());
        env.insert("GITHUB_ACTION_REPOSITORY".into(), part());
        env.insert("GITHUB_ACTION_REF".into(), part());
        env
    }

    /// The environment of `uses: docker://image`: its `with`, but for the
    /// two keys that say what to run.
    #[must_use]
    pub fn docker_env(
        with: &Map<String, Value>,
        env: &BTreeMap<String, String>,
    ) -> BTreeMap<String, String> {
        let mut env = env.clone();
        for (name, value) in with {
            if name != "args" && name != "entrypoint" {
                env.insert(Self::variable(name), Loose::to_text(value));
            }
        }
        env
    }

    /// The environment of a composite action's steps, which read `inputs`
    /// rather than the variables.
    pub fn forget(env: &mut BTreeMap<String, String>) {
        env.retain(|name, _| !name.starts_with("INPUT_"));
    }
}
