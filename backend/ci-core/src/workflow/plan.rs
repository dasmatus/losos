//! One job of a workflow to the jobs that run: its `if`, its matrix, and
//! everything that may be worked out before it runs.

use super::desktop::DesktopJob;
use super::fields::JobFields;
use super::lists::Texts;
use super::matrix::Matrix;
use super::Workflow;
use crate::expr::{Loose, Scope};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use serde_json::{json, Map, Value};

/// One combination of a job's matrix, with what the planner worked out.
#[derive(Debug, Clone, PartialEq)]
pub struct Planned {
    /// The check's name: `test (20, ubuntu)`.
    pub name: String,
    pub matrix: Map<String, Value>,
    /// What the runner gets (`exec`).
    pub payload: Value,
    pub timeout_minutes: u32,
    /// `runs-on` names `self-hosted`: the job stays on this box.
    pub self_hosted: bool,
    /// `runs-on: [losos-desktop, <computer>]`: the job waits on this box
    /// for that joined LosOS Desktop computer ([`DesktopJob`]).
    pub desktop: Option<String>,
    /// `continue-on-error`: a failure does not fail the run.
    pub continue_on_error: bool,
}

/// A job whose needs are done.
struct Planner<'a> {
    workflow: &'a Workflow,
    id: &'a str,
    job: &'a Value,
    github: &'a Value,
    needs: &'a Map<String, Value>,
}

impl Workflow {
    /// Plan job `id` now that its needs are done. `Ok(None)`: its `if` says
    /// no (skipped).
    ///
    /// # Errors
    /// What in the job cannot be worked out, or is not allowed.
    pub fn plan_job(
        &self,
        id: &str,
        github: &Value,
        needs: &Map<String, Value>,
        needs_failed: bool,
        cancelled: bool,
    ) -> Result<Option<Vec<Planned>>, String> {
        let planner = Planner {
            workflow: self,
            id,
            job: self.job(id),
            github,
            needs,
        };
        let contexts = planner.contexts();
        let scope = Scope {
            failed: needs_failed,
            cancelled,
            ..Scope::new(&contexts)
        };
        planner.plan(&scope)
    }
}

impl Planner<'_> {
    fn contexts(&self) -> Map<String, Value> {
        let mut contexts = Map::new();
        contexts.insert("github".into(), self.github.clone());
        contexts.insert("needs".into(), Value::Object(self.needs.clone()));
        contexts.insert("vars".into(), json!({}));
        contexts.insert("inputs".into(), json!({}));
        contexts
    }

    fn plan(&self, scope: &Scope<'_>) -> Result<Option<Vec<Planned>>, String> {
        let id = self.id;
        let cond = self.job.get("if").map(Loose::to_text);
        let wanted = scope
            .condition(cond.as_deref())
            .map_err(|err| format!("jobs.{id}.if: {err}"))?;
        if !wanted {
            return Ok(None);
        }
        let strategy = match self.job.get("strategy") {
            Some(strategy) => scope
                .interpolate_value(strategy)
                .map_err(|err| format!("jobs.{id}.strategy: {err}"))?,
            None => Value::Null,
        };
        let combos = Matrix::expand(strategy.get("matrix").unwrap_or(&Value::Null))
            .map_err(|err| format!("jobs.{id}: {err}"))?;
        let total = combos.len();
        let fail_fast = strategy.get("fail-fast").is_none_or(Loose::truthy);
        let mut out = Vec::new();
        for (index, matrix) in combos.into_iter().enumerate() {
            let mut contexts = scope.contexts.clone();
            contexts.insert("matrix".into(), Value::Object(matrix.clone()));
            contexts.insert(
                "strategy".into(),
                json!({ "fail-fast": fail_fast, "job-index": index, "job-total": total, "max-parallel": total }),
            );
            out.push(self.combination(&contexts, matrix)?);
        }
        Ok(Some(out))
    }

    /// One combination, with its matrix and strategy in `contexts`.
    fn combination(
        &self,
        contexts: &Map<String, Value>,
        matrix: Map<String, Value>,
    ) -> Result<Planned, String> {
        let (id, job) = (self.id, self.job);
        let scope = Scope::new(contexts);
        let fields = JobFields {
            id,
            job,
            scope: &scope,
        };
        let name = fields.name(&matrix)?;
        let labels = Self::labels(&fields.value("runs-on")?);
        if labels.is_empty() && job.get("container").is_none() {
            return Err(format!("jobs.{id}: runs-on names no runner"));
        }
        let desktop =
            DesktopJob::read(&labels, job, &scope).map_err(|err| format!("jobs.{id}: {err}"))?;
        let container = fields.value("container")?;
        let services = fields.value("services")?;
        let timeout_minutes = fields.timeout_minutes()?;
        let continue_on_error = fields.continue_on_error()?;
        let mut github = self.github.clone();
        github["job"] = json!(id);
        let payload = match &desktop {
            // The computer gets the steps filled in, and nothing it does not
            // use: no environment, no contexts.
            Some(desktop) => json!({
                "workflow": self.workflow.name,
                "jobId": id,
                "name": name,
                "desktop": desktop.computer,
                "steps": desktop.steps,
                "timeoutMinutes": timeout_minutes,
            }),
            None => json!({
                "workflow": self.workflow.name,
                "workflowFile": self.workflow.file,
                "jobId": id,
                "name": name,
                "runsOn": labels,
                "container": container,
                "services": services,
                "env": fields.env(&self.workflow.doc),
                "defaults": fields.defaults(&self.workflow.doc),
                "steps": job.get("steps").cloned().unwrap_or(json!([])),
                "outputs": job.get("outputs").cloned().unwrap_or(json!({})),
                "timeoutMinutes": timeout_minutes,
                "contexts": {
                    "github": github,
                    "needs": self.needs,
                    "matrix": matrix,
                    "strategy": contexts["strategy"],
                    "vars": {},
                    "inputs": {},
                    "secrets": { "GITHUB_TOKEN": "" },
                },
            }),
        };
        Ok(Planned {
            self_hosted: desktop.is_none()
                && labels
                    .iter()
                    .any(|label| label.eq_ignore_ascii_case("self-hosted")),
            desktop: desktop.map(|desktop| desktop.computer),
            name,
            matrix,
            payload,
            timeout_minutes,
            continue_on_error,
        })
    }

    /// `runs-on`: a label, a list of them, or a mapping with `labels`.
    fn labels(runs_on: &Value) -> Vec<String> {
        match runs_on {
            Value::Object(map) => Texts::of(map.get("labels")).unwrap_or_default(),
            other => Texts::of(Some(other)).unwrap_or_default(),
        }
    }
}
