//! One step as the workflow wrote it: its name, condition, environment,
//! timeout and folder, worked out in the contexts of the moment.

use crate::expr::{Loose, Scope};
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use core::time::Duration;
use losos_states::State;
use serde_json::{json, Map, Value};

/// A step of a job or of a composite action.
#[derive(Clone, Copy, losos_fields::Fields)]
#[fields(names(value), get, new)]
pub struct Step<'a>(&'a Value);

/// A step's result, as `steps.<id>` holds it.
#[derive(Debug, Clone, PartialEq, losos_fields::Fields)]
#[fields(get(outcome), edit(outputs), new)]
pub struct StepResult {
    outcome: State,
    outputs: Map<String, Value>,
}

impl StepResult {
    /// `outcome`, with no outputs.
    #[must_use]
    pub fn of(outcome: State) -> StepResult {
        StepResult {
            outcome,
            outputs: Map::new(),
        }
    }

    /// What the job goes on with: a step that may fail did not.
    #[must_use]
    pub fn conclusion(&self, may_fail: bool) -> State {
        if self.outcome == State::Failure && may_fail {
            State::Success
        } else {
            self.outcome
        }
    }

    /// The step in the `steps` context.
    #[must_use]
    pub fn context(self, conclusion: State) -> Value {
        json!({ "outcome": self.outcome, "conclusion": conclusion, "outputs": self.outputs })
    }
}

impl Step<'_> {
    /// The step's `id`, or one no expression can name.
    #[must_use]
    pub fn id(self, index: usize) -> String {
        self.0
            .get("id")
            .map_or_else(|| format!("__{index}"), Loose::to_text)
    }

    /// `env` for the step: the job's, `$GITHUB_ENV`'s, the step's own.
    /// # Errors
    /// What is wrong with an expression in the step's own.
    pub fn env(
        self,
        outer: &BTreeMap<String, String>,
        set: &BTreeMap<String, String>,
        scope: &Scope<'_>,
    ) -> Result<BTreeMap<String, String>, String> {
        let mut env = outer.clone();
        env.extend(
            set.iter()
                .map(|(name, value)| (name.clone(), value.clone())),
        );
        if let Some(Value::Object(own)) = self.0.get("env") {
            let mut contexts = scope.contexts().clone();
            contexts.insert("env".into(), json!(env));
            let scope = (*scope).with_contexts(&contexts);
            for (name, value) in own {
                let value = scope
                    .interpolate_value(value)
                    .map_err(|why| format!("env.{name}: {why}"))?;
                env.insert(name.clone(), Loose::to_text(&value));
            }
        }
        Ok(env)
    }

    /// The step's name in the log.
    #[must_use]
    pub fn title(self, index: usize, scope: &Scope<'_>) -> String {
        if let Some(name) = self.0.get("name") {
            let name = Loose::to_text(name);
            return scope.interpolate(&name).unwrap_or(name);
        }
        match (self.0.get("run"), self.0.get("uses")) {
            (Some(run), _) => format!(
                "Run {}",
                Loose::to_text(run).lines().next().unwrap_or("").trim()
            ),
            (None, Some(uses)) => format!("Run {}", Loose::to_text(uses)),
            _ => format!("Step {}", index + 1),
        }
    }

    /// The step's `if:`.
    /// # Errors
    /// What is wrong with the expression.
    pub fn runs(self, scope: &Scope<'_>) -> Result<bool, String> {
        let condition = self.0.get("if").map(Loose::to_text);
        scope.condition(condition.as_deref())
    }

    /// The step's `continue-on-error`.
    #[must_use]
    pub fn may_fail(self, scope: &Scope<'_>) -> bool {
        self.0.get("continue-on-error").is_some_and(|value| {
            scope
                .interpolate_value(value)
                .is_ok_and(|value| Loose::truthy(&value))
        })
    }

    /// The step's `timeout-minutes`, between a second and six hours.
    #[must_use]
    pub fn timeout(self, scope: &Scope<'_>) -> Duration {
        self.0
            .get("timeout-minutes")
            .and_then(|value| scope.interpolate_value(value).ok())
            .and_then(|value| Loose::to_text(&value).trim().parse::<f64>().ok())
            .map_or(Duration::from_hours(6), |minutes| {
                Duration::from_secs_f64((minutes * 60.0).clamp(1.0, 6.0 * 3600.0))
            })
    }

    /// The step's `working-directory`, else the job's, in `workspace`.
    #[must_use]
    pub fn cwd(self, workspace: &str, defaults: &Value, scope: &Scope<'_>) -> String {
        let asked = self
            .0
            .get("working-directory")
            .or_else(|| defaults.pointer("/run/working-directory"))
            .map_or_default(|value| {
                scope
                    .interpolate(&Loose::to_text(value))
                    .unwrap_or_default()
            });
        if asked.starts_with('/') {
            asked
        } else if asked.is_empty() {
            workspace.into()
        } else {
            format!("{workspace}/{asked}")
        }
    }

    /// The step's `with`, interpolated.
    /// # Errors
    /// What is wrong with an expression in it.
    pub fn with(self, scope: &Scope<'_>) -> Result<Map<String, Value>, String> {
        let Some(with) = self.0.get("with") else {
            return Ok(Map::new());
        };
        match scope.interpolate_value(with)? {
            Value::Object(with) => Ok(with),
            _ => Ok(Map::new()),
        }
    }
}

#[cfg(test)]
mod tests;
