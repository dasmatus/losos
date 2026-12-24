//! Planning a run's jobs as their `needs` finish.

use super::super::db::{Job, NewJob, Run};
use super::super::workflow::{self, Planned, Workflow};
use super::{desktop_placement, need_result, Ci};
use losos_states::State;
use serde_json::{json, Map, Value};

impl Ci {
    /// Plan every job whose `needs` are all over; whether any was planned,
    /// since its outcome (skipped, an error) can unblock another.
    pub(super) fn plan_round(
        &self,
        run: &Run,
        wf: &Workflow,
        github: &Value,
    ) -> anyhow::Result<bool> {
        let jobs = self.store.jobs(run.id)?;
        let mut planned_any = false;
        for key in &wf.jobs {
            if jobs.iter().any(|job| &job.job_key == key) {
                continue;
            }
            let needs = workflow::needs_of(wf.job(key));
            let rows_of = |need: &String| -> Vec<&Job> {
                jobs.iter().filter(|job| &job.job_key == need).collect()
            };
            let ready = needs.iter().all(|need| {
                let rows = rows_of(need);
                !rows.is_empty() && rows.iter().all(|job| job.state.is_over())
            });
            if !ready {
                continue;
            }
            let mut ctx = Map::new();
            let mut needs_failed = false;
            for need in &needs {
                let rows = rows_of(need);
                let result = need_result(&rows);
                needs_failed |= result != State::Success;
                let mut outputs = Map::new();
                for row in &rows {
                    for (name, value) in &row.outputs {
                        outputs.insert(name.clone(), value.clone());
                    }
                }
                ctx.insert(
                    need.clone(),
                    json!({ "result": result, "outputs": outputs }),
                );
            }
            planned_any = true;
            let none = Map::new();
            match workflow::plan_job(wf, key, github, &ctx, needs_failed, false) {
                Ok(None) => {
                    self.store
                        .add_job(run.id, &NewJob::bare(key, State::Skipped, &none))?;
                }
                Err(why) => {
                    let job = self
                        .store
                        .add_job(run.id, &NewJob::bare(key, State::Error, &none))?;
                    self.append_log(job, &format!("{why}\n"));
                }
                Ok(Some(list)) => self.place(run, key, &list)?,
            }
        }
        Ok(planned_any)
    }

    /// Queue each planned combination where it runs: the edge, a LosOS
    /// Desktop computer, or this box's runner.
    fn place(&self, run: &Run, key: &str, list: &[Planned]) -> anyhow::Result<()> {
        for planned in list {
            let placement = match &planned.desktop {
                Some(computer) => desktop_placement(computer),
                None => self.placement(run, planned.self_hosted).to_string(),
            };
            let job = self.store.add_job(
                run.id,
                &NewJob {
                    key,
                    name: &planned.name,
                    matrix: &planned.matrix,
                    state: State::Queued,
                    placement: &placement,
                    payload: &planned.payload,
                    continue_on_error: planned.continue_on_error,
                },
            )?;
            if placement == "mesh" {
                self.submit(
                    run,
                    job,
                    &planned.name,
                    &planned.payload,
                    planned.timeout_minutes,
                );
            } else if let Some(computer) = &planned.desktop {
                self.append_log(
                    job,
                    &format!("Waiting for the LosOS Desktop computer {computer}.\n"),
                );
            } else if planned.self_hosted {
                self.append_log(
                    job,
                    "Waiting for this box's runner (runs-on: self-hosted).\n",
                );
            } else {
                self.append_log(job, "Waiting for this box's runner.\n");
            }
        }
        Ok(())
    }
}
