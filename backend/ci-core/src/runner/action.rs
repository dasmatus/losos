//! What an action's `action.yml` makes of a step: its inputs, how it runs
//! and what comes out.

mod inputs;

pub use inputs::Inputs;

use crate::expr::{Loose, Scope};
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use serde_json::{json, Map, Value};

/// An `action.yml`, read as JSON.
#[derive(Clone, Copy, losos_fields::Fields)]
#[fields(names(value), new)]
pub struct Manifest<'a>(&'a Value);

/// How an action runs, by its `runs.using`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Using {
    Node,
    Composite,
    Docker,
}

impl<'a> Manifest<'a> {
    /// # Errors
    /// With the `runs.using` in lower case, when LosOS cannot run it.
    pub fn using(self) -> Result<Using, String> {
        let using = self
            .program("using")
            .unwrap_or_default()
            .to_ascii_lowercase();
        match using.as_str() {
            "composite" => Ok(Using::Composite),
            "docker" => Ok(Using::Docker),
            node if node.starts_with("node") => Ok(Using::Node),
            _ => Err(using),
        }
    }

    fn run(self, key: &str) -> Option<&'a Value> {
        self.0.get("runs").and_then(|runs| runs.get(key))
    }

    /// A key of `runs`, such as `pre` or `entrypoint`.
    #[must_use]
    pub fn program(self, key: &str) -> Option<String> {
        self.run(key).map(Loose::to_text)
    }

    /// When a JavaScript action's `post` runs.
    #[must_use]
    pub fn post_condition(self) -> String {
        self.program("post-if").unwrap_or_else(|| "always()".into())
    }

    /// A composite action's steps.
    #[must_use]
    pub fn steps(self) -> &'a [Value] {
        self.run("steps")
            .and_then(Value::as_array)
            .map_or(&[], Vec::as_slice)
    }

    /// A composite action's outputs, from its steps.
    #[must_use]
    pub fn outputs(self, scope: &Scope<'_>) -> Map<String, Value> {
        let declared = self.0.get("outputs").and_then(Value::as_object);
        declared
            .into_iter()
            .flatten()
            .map(|(name, output)| {
                let value = output
                    .get("value")
                    .map_or_default(|value| Self::fill(value, scope));
                (name.clone(), json!(value))
            })
            .collect()
    }

    fn fill(value: &Value, scope: &Scope<'_>) -> String {
        scope
            .interpolate(&Loose::to_text(value))
            .unwrap_or_default()
    }

    /// A container action's arguments.
    #[must_use]
    pub fn args(self, scope: &Scope<'_>) -> Vec<String> {
        let args = self.run("args").and_then(Value::as_array);
        args.into_iter()
            .flatten()
            .map(|value| Self::fill(value, scope))
            .collect()
    }

    /// A container action's own `env`, added to the step's.
    pub fn add_env(self, env: &mut BTreeMap<String, String>, scope: &Scope<'_>) {
        let own = self.run("env").and_then(Value::as_object);
        for (name, value) in own.into_iter().flatten() {
            env.insert(name.clone(), Self::fill(value, scope));
        }
    }
}

#[cfg(test)]
mod tests;
