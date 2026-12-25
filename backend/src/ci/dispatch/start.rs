//! New runs: from an event, the Run button, or a run started again.

use super::{Ci, Incoming};
use crate::ci::db::NewRun;
use crate::ci::workflow::{self, Event, Workflow};
use losos_ci_core::dispatch::StoredEvent;
use losos_states::State;
use serde_json::Value;

/// What an event says of every run it starts, borrowed while they are
/// written.
struct Origin<'a> {
    inc: &'a Incoming,
    event_json: String,
    git_ref: String,
    title: String,
}

impl<'a> Origin<'a> {
    fn of(inc: &'a Incoming) -> Origin<'a> {
        Origin {
            inc,
            event_json: StoredEvent::write(inc.event()).to_string(),
            git_ref: inc.event().git_ref(),
            title: inc.event().title(),
        }
    }

    /// The run of the workflow `name`, whose `file` holds `text`.
    fn run(&'a self, file: &'a str, text: &'a str, name: &'a str) -> NewRun<'a> {
        NewRun::build()
            .owner(self.inc.owner())
            .repo(self.inc.repo())
            .private(self.inc.private())
            .workflow_file(file)
            .workflow_name(name)
            .workflow_text(text)
            .event(self.inc.event().name())
            .event_json(&self.event_json)
            .sha(self.inc.event().sha())
            .git_ref(&self.git_ref)
            .title(&self.title)
            .actor(self.inc.event().actor())
            .done()
    }
}

impl Ci {
    /// A push: a run for every workflow it starts.
    pub(crate) fn on_event(&self, inc: &Incoming) -> anyhow::Result<Vec<i64>> {
        let archive = self
            .forge
            .archive(inc.owner(), inc.repo(), inc.event().sha())?;
        self.start_runs(inc, &archive, None)
    }

    /// `workflow_dispatch`: the Run button on one workflow at one ref.
    pub(crate) fn dispatch(
        &self,
        owner: &str,
        repo: &str,
        file: &str,
        git_ref: &str,
        actor: &str,
    ) -> anyhow::Result<i64> {
        let info = self.forge.info(owner, repo, actor, git_ref)?;
        let sha = info
            .sha()
            .clone()
            .ok_or_else(|| anyhow::anyhow!("{git_ref} names no commit"))?;
        let archive = self.forge.archive(owner, repo, &sha)?;
        let inc = Incoming::build()
            .owner(owner.into())
            .repo(repo.into())
            .private(info.private())
            .event(Event::Dispatch {
                r#ref: info.r#ref().clone(),
                sha,
                actor: actor.into(),
            })
            .done();
        let runs = self.start_runs(&inc, &archive, Some(file))?;
        runs.into_iter()
            .next()
            .ok_or_else(|| anyhow::anyhow!("{file} has no workflow_dispatch trigger"))
    }

    /// The workflows a commit's tree holds that the Run button may start.
    pub fn dispatchable(archive: &[u8]) -> Vec<(String, String)> {
        workflow::files_in_archive(archive)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|(file, text)| workflow::parse(&file, &text).ok())
            .filter(Workflow::dispatchable)
            .map(|wf| (wf.file().clone(), wf.name().clone()))
            .collect()
    }

    fn start_runs(
        &self,
        inc: &Incoming,
        archive: &[u8],
        only: Option<&str>,
    ) -> anyhow::Result<Vec<i64>> {
        let files = workflow::files_in_archive(archive)?;
        let origin = Origin::of(inc);
        let mut runs = Vec::new();
        for (file, text) in files {
            if only.is_some_and(|wanted| wanted != file) {
                continue;
            }
            let wf = match workflow::parse(&file, &text) {
                Ok(wf) => wf,
                Err(why) => {
                    // A broken workflow is a run that never started, the way
                    // GitHub shows one.
                    let name = file.rsplit('/').next().unwrap_or(&file);
                    let new = origin.run(&file, &text, name);
                    runs.push(self.store.create_run(&new, State::Error, &why)?);
                    continue;
                }
            };
            if !wf.started_by(inc.event()) {
                continue;
            }
            let new = origin.run(&file, &text, wf.name());
            let run = self.store.create_run(&new, State::Queued, "")?;
            self.save_archive(run, archive)?;
            runs.push(run);
        }
        for &run in &runs {
            if let Err(e) = self.advance(run) {
                tracing::warn!(target: "ci", "run {run}: {e:#}");
            }
        }
        Ok(runs)
    }

    /// A run again, from the same commit and the same event.
    pub(crate) fn rerun(&self, id: i64, actor: &str) -> anyhow::Result<i64> {
        let run = self
            .store
            .run(id)?
            .ok_or_else(|| anyhow::anyhow!("there is no run {id}"))?;
        let event: Value = serde_json::from_str(run.event_json())?;
        if StoredEvent::is_pull_request(&event) {
            anyhow::bail!("run {id} built a pull request, and LosOS Repos checks those now");
        }
        let event = StoredEvent::read(&event)
            .ok_or_else(|| anyhow::anyhow!("run {id}'s event cannot be read"))?;
        let archive = self.forge.archive(run.owner(), run.repo(), run.sha())?;
        let inc = Incoming::build()
            .owner(run.owner().clone())
            .repo(run.repo().clone())
            .private(run.private())
            .event(StoredEvent::again(event, actor))
            .done();
        self.start_again(&inc, &archive, run.workflow_file())?
            .ok_or_else(|| anyhow::anyhow!("the workflow is gone from the commit"))
    }

    /// [`Self::start_runs`] for the one workflow `wanted` whatever its
    /// triggers say, as a re-run must. `None`: the commit has no such file.
    fn start_again(
        &self,
        inc: &Incoming,
        archive: &[u8],
        wanted: &str,
    ) -> anyhow::Result<Option<i64>> {
        let files = workflow::files_in_archive(archive)?;
        let Some((file, text)) = files.into_iter().find(|(file, _)| file == wanted) else {
            return Ok(None);
        };
        let wf = workflow::parse(&file, &text).map_err(anyhow::Error::msg)?;
        let origin = Origin::of(inc);
        let new = origin.run(&file, &text, wf.name());
        let run = self.store.create_run(&new, State::Queued, "")?;
        self.save_archive(run, archive)?;
        self.advance(run)?;
        Ok(Some(run))
    }
}
