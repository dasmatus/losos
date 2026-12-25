//! Planning a run's jobs as their `needs` finish.

use super::super::db::{NewJob, Run};
use super::super::workflow::{Planned, Workflow};
use super::Ci;
use losos_ci_core::dispatch::{Placement, Round, RunJobs};
use losos_states::State;
use serde_json::{Map, Value};

impl Ci {
    /// Plan every job whose `needs` are all over; whether any was planned,
    /// since its outcome (skipped, an error) can unblock another.
    pub(super) fn plan_round(
        &self,
        run: &Run,
        wf: &Workflow,
        github: &Value,
    ) -> anyhow::Result<bool> {
        let jobs = self.store.jobs(run.id())?;
        let runs = RunJobs::new(wf.jobs(), &jobs);
        let round = Round::build()
            .workflow(wf)
            .github(github)
            .jobs(&runs)
            .done();
        let mut planned_any = false;
        for key in wf.jobs() {
            let Some(plan) = round.plan(key) else {
                continue;
            };
            planned_any = true;
            let none = Map::new();
            match plan {
                Ok(None) => {
                    self.store
                        .add_job(run.id(), &NewJob::bare(key, State::Skipped, &none))?;
                }
                Err(why) => {
                    let job = self
                        .store
                        .add_job(run.id(), &NewJob::bare(key, State::Error, &none))?;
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
            let placement = self.placement(run, planned);
            let job = self.store.add_job(
                run.id(),
                &NewJob::build()
                    .key(key)
                    .name(planned.name())
                    .matrix(planned.matrix())
                    .state(State::Queued)
                    .placement(&placement.word())
                    .payload(planned.payload())
                    .continue_on_error(planned.continue_on_error())
                    .done(),
            )?;
            match placement.waiting(planned.self_hosted()) {
                Some(line) => self.append_log(job, &line),
                None => self.submit(run, job, planned),
            }
        }
        Ok(())
    }

    /// Where a planned job runs: with no edge in reach, on this box.
    fn placement<'a>(&self, run: &Run, planned: &'a Planned) -> Placement<'a> {
        let keep_home = run.private() && !self.private_on_mesh;
        Placement::fixed(planned, keep_home).unwrap_or_else(|| {
            if self.mesh.reachable() {
                Placement::Mesh
            } else {
                Placement::Here
            }
        })
    }
}
