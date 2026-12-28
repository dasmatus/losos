//! GitHub Actions workflows: what `.github/workflows/*.yml` says, which ones
//! an event starts, and the jobs that run (one per matrix combination).
//! GitHub's syntax, less what needs its own services: no `jobs.<id>.uses`,
//! `paths` filters are ignored, `secrets` is empty, `schedule` never fires.

mod context;
mod desktop;
mod event;
mod fields;
mod lists;
mod matrix;
mod needs;
mod plan;
#[cfg(test)]
mod tests;
mod trigger;

pub use context::RunInfo;
pub use desktop::{DesktopAction, DesktopJob};
pub use event::Event;
pub use matrix::Matrix;
pub use plan::Planned;
pub use trigger::Trigger;

use crate::expr::Loose;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use needs::Needs;
use serde_json::{Map, Value};

/// A parsed workflow file.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(get(file, name, doc, jobs), edit(jobs))]
pub struct Workflow {
    /// `.github/workflows/ci.yml`.
    file: String,
    /// `name:`, or the file's path as GitHub shows it.
    name: String,
    on: Vec<Trigger>,
    /// The whole document as JSON, for the planner.
    doc: Map<String, Value>,
    /// The jobs in file order.
    jobs: Vec<String>,
}

impl Workflow {
    /// Read one workflow file, its YAML already turned into JSON.
    ///
    /// # Errors
    /// Why LosOS does not run this workflow, with the file's name in front.
    pub fn from_document(file: &str, document: Value) -> Result<Workflow, String> {
        Self::read(file, document).map_err(|err| format!("{file}: {err}"))
    }

    fn read(file: &str, document: Value) -> Result<Workflow, String> {
        let Value::Object(doc) = document else {
            return Err("a workflow is a mapping".into());
        };
        let on = doc
            .get("on")
            .or_else(|| doc.get("true"))
            .ok_or("there is no `on:`")?;
        let on = Trigger::read(on)?;
        let Some(Value::Object(jobs)) = doc.get("jobs") else {
            return Err("there is no `jobs:`".into());
        };
        if jobs.is_empty() {
            return Err("`jobs:` is empty".into());
        }
        for (id, job) in jobs {
            Self::check_job(id, job, jobs)?;
        }
        let order: Vec<String> = jobs.keys().cloned().collect();
        Needs::new(jobs).cycle_free(&order)?;
        let name = doc
            .get("name")
            .map(Loose::to_text)
            .filter(|name| !name.trim().is_empty())
            .unwrap_or_else(|| file.to_string());
        Ok(Workflow {
            file: file.to_string(),
            name,
            on,
            doc,
            jobs: order,
        })
    }

    fn check_job(id: &str, job: &Value, jobs: &Map<String, Value>) -> Result<(), String> {
        if !job.is_object() {
            return Err(format!("job {id} is not a mapping"));
        }
        if job.get("uses").is_some() {
            return Err(format!(
                "job {id} calls a reusable workflow, which LosOS does not run yet"
            ));
        }
        if job.get("steps").and_then(Value::as_array).is_none() {
            return Err(format!("job {id} has no steps"));
        }
        for need in Self::needs_of(job) {
            if !jobs.contains_key(&need) {
                return Err(format!("job {id} needs {need}, which is not a job here"));
            }
        }
        Ok(())
    }

    /// `needs:` of one job.
    #[must_use]
    pub fn needs_of(job: &Value) -> Vec<String> {
        Needs::of(job)
    }

    /// Whether `event` starts this workflow.
    #[must_use]
    pub fn started_by(&self, event: &Event) -> bool {
        self.on.iter().any(|trigger| trigger.takes(event))
    }

    /// Whether the Run button may start it.
    #[must_use]
    pub fn dispatchable(&self) -> bool {
        self.on
            .iter()
            .any(|trigger| *trigger.event() == "workflow_dispatch")
    }

    /// What the file says about job `id`; null when it has none.
    #[must_use]
    pub fn job(&self, id: &str) -> &Value {
        self.doc
            .get("jobs")
            .and_then(|jobs| jobs.get(id))
            .unwrap_or(&Value::Null)
    }
}
