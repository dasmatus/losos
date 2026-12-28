//! The fields of one combination of a job, worked out with its matrix.

use crate::expr::{Loose, Scope};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde_json::{json, Map, Value};

/// A job's YAML with the scope of one of its combinations.
#[derive(losos_fields::Fields)]
#[fields(build)]
pub(super) struct JobFields<'a> {
    id: &'a str,
    job: &'a Value,
    scope: &'a Scope<'a>,
}

impl JobFields<'_> {
    fn at(&self, what: &str, err: &str) -> String {
        format!("jobs.{}.{what}: {err}", self.id)
    }

    /// `key` with its expressions filled in; null when the job has none.
    pub(super) fn value(&self, key: &str) -> Result<Value, String> {
        match self.job.get(key) {
            Some(raw) => self
                .scope
                .interpolate_value(raw)
                .map_err(|err| self.at(key, &err)),
            None => Ok(Value::Null),
        }
    }

    /// `name`, else the job's id with the combination's values.
    pub(super) fn name(&self, matrix: &Map<String, Value>) -> Result<String, String> {
        if let Some(name) = self.job.get("name") {
            return self
                .scope
                .interpolate(&Loose::to_text(name))
                .map_err(|err| self.at("name", &err));
        }
        if matrix.is_empty() {
            return Ok(self.id.to_string());
        }
        let values: Vec<String> = matrix
            .values()
            .map(|value| match value {
                Value::Object(_) | Value::Array(_) => {
                    serde_json::to_string(value).unwrap_or_default()
                }
                _ => Loose::to_text(value),
            })
            .collect();
        Ok(format!("{} ({})", self.id, values.join(", ")))
    }

    /// Whole minutes, 1 to 360 (the default); an unreadable number is none.
    pub(super) fn timeout_minutes(&self) -> Result<u32, String> {
        let timeout = match self.job.get("timeout-minutes") {
            Some(_) => self.value("timeout-minutes")?,
            None => json!(360),
        };
        let minutes = Loose::to_text(&timeout)
            .trim()
            .parse::<f64>()
            .unwrap_or(360.0);
        let minutes = minutes.clamp(1.0, 360.0);
        Ok(format!("{:.0}", minutes - minutes % 1.0)
            .parse::<u32>()
            .unwrap_or(0))
    }

    pub(super) fn continue_on_error(&self) -> Result<bool, String> {
        Ok(match self.job.get("continue-on-error") {
            Some(_) => Loose::truthy(&self.value("continue-on-error")?),
            None => false,
        })
    }

    /// The workflow's `env` with the job's own over it.
    pub(super) fn env(&self, doc: &Map<String, Value>) -> Map<String, Value> {
        let mut env = doc
            .get("env")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        if let Some(job_env) = self.job.get("env").and_then(Value::as_object) {
            for (name, value) in job_env {
                env.insert(name.clone(), value.clone());
            }
        }
        env
    }

    /// Merge `defaults:` of the workflow and of the job, the job's winning.
    pub(super) fn defaults(&self, doc: &Map<String, Value>) -> Value {
        let mut run = doc
            .get("defaults")
            .and_then(|defaults| defaults.get("run"))
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        if let Some(job_run) = self
            .job
            .get("defaults")
            .and_then(|defaults| defaults.get("run"))
            .and_then(Value::as_object)
        {
            for (name, value) in job_run {
                run.insert(name.clone(), value.clone());
            }
        }
        json!({ "run": run })
    }
}
