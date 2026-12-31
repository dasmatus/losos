//! One import, step by step.

use super::again::Again;
use super::github::Github;
use super::under_way::Going;
use super::Stop;
use crate::forge::db::{Repo, Rows};
use crate::forge::server::State;
use crate::forge::{statuses, tracker};
use losos_forge_core::github::{
    Check, CheckRuns, Entry, Listed, Marks, Page, Phase, Pull, Trouble,
};
use std::path::PathBuf;

#[derive(losos_fields::Fields)]
#[fields(new)]
pub(super) struct Work<'a> {
    state: &'a State,
    repo: &'a Repo,
    github: &'a Github,
    going: &'a Going,
}

impl Work<'_> {
    /// All of it. What stopped it is kept for the pages.
    pub(super) fn run(&self) {
        let store = self.state.store();
        // A failure after the repository went is no news to anyone.
        let went = self.steps();
        let kept = match self.still_wanted().and(went) {
            Ok(()) => store.set_import(self.repo.id(), Phase::Done),
            Err(Stop::CalledOff) => return,
            Err(Stop::Said(trouble)) => store.stop_import(self.repo.id(), trouble),
            Err(Stop::Broke(error)) => {
                tracing::error!(error = ?error, "an import from GitHub broke");
                store.stop_import(self.repo.id(), Trouble::Box)
            }
        };
        if let Err(error) = kept {
            tracing::error!(error = ?error, "how an import went was not kept");
        }
    }

    fn begin(&self, phase: Phase) -> Result<(), Stop> {
        self.still_wanted()?;
        Ok(self.state.store().set_import(self.repo.id(), phase)?)
    }

    /// Asked before every write, since GitHub may take minutes to answer.
    fn still_wanted(&self) -> Result<(), Stop> {
        if self.going.is_called_off() {
            return Err(Stop::CalledOff);
        }
        Ok(())
    }

    /// One question to GitHub, asked again when no answer comes.
    fn ask<T>(&self, question: impl Fn(&Github) -> Result<T, Trouble>) -> Result<T, Stop> {
        Again::new(self.going, self.github.patience()).ask(|| question(self.github))
    }

    fn dir(&self) -> PathBuf {
        let (owner, name) = (self.repo.owner(), self.repo.name());
        self.state.config().repo_path(owner, name)
    }

    fn steps(&self) -> Result<(), Stop> {
        let mut rows = Rows::new(self.state.store(), self.repo.id());
        self.begin(Phase::Code)?;
        if let Some(bundle) = self.ask(Github::code)? {
            self.still_wanted()?;
            self.state.git().take_bundle(&self.dir(), bundle)?;
        }
        self.begin(Phase::Issues)?;
        self.pages(Page::Issues, |entries: Vec<Entry>| {
            let issues: Vec<_> = entries.into_iter().filter(|one| !one.is_pull()).collect();
            Ok(rows.issues(&issues)?)
        })?;
        self.begin(Phase::Pulls)?;
        let mut open = Vec::new();
        self.pages(Page::Pulls, |pulls: Vec<Pull>| {
            let based = pulls.into_iter().map(|pull| self.based(pull));
            let pulls = based.collect::<anyhow::Result<Vec<_>>>()?;
            rows.pulls(&pulls)?;
            open.extend(
                pulls
                    .into_iter()
                    .map(|(pull, _)| pull)
                    .filter(Pull::is_open),
            );
            Ok(())
        })?;
        self.begin(Phase::Comments)?;
        self.pages(Page::Comments, |said| Ok(rows.comments(&said)?))?;
        // GitHub lists reviews of one pull request at a time, so only the
        // open ones, whose verdicts still count, are asked about.
        for pull in &open {
            let asked = Page::Reviews(pull.number());
            let reviews: Listed<_> = self.ask(|github| github.list(asked))?;
            self.still_wanted()?;
            rows.reviews(pull.number(), &reviews.into_entries())?;
        }
        self.pages(Page::LineComments, |lines| Ok(rows.lines(&lines)?))?;
        self.begin(Phase::Checks)?;
        for pull in &open {
            self.checks(pull.head())?;
        }
        tracker::adopt::adopt_repo_issues(self.state.store())?;
        Ok(())
    }

    /// Every page of a list, one after another.
    fn pages<T: serde::de::DeserializeOwned>(
        &self,
        page: impl Fn(usize) -> Page<'static>,
        mut keep: impl FnMut(Vec<T>) -> Result<(), Stop>,
    ) -> Result<(), Stop> {
        for number in 1.. {
            let listed: Listed<T> = self.ask(|github| github.list(page(number)))?;
            let more = listed.more();
            self.still_wanted()?;
            keep(listed.into_entries())?;
            if !more {
                break;
            }
        }
        Ok(())
    }

    /// A pull request and the commit its changes are counted from. One from
    /// a fork gets a branch here while it is open.
    fn based(&self, pull: Pull) -> anyhow::Result<(Pull, String)> {
        let (git, dir) = (self.state.git(), self.dir());
        if pull.is_open() {
            let kept = format!("refs/pull/{}/head", pull.number());
            if pull.is_from_a_fork() && git.commit_of(&dir, pull.head())?.is_some() {
                git.branch_at(&dir, &pull.branch(), &kept)?;
            }
            let base = pull.base().to_owned();
            return Ok((pull, base));
        }
        // GitHub may have dropped the commit the base was at. What the merge
        // stands on is next best, then the head itself: no changes.
        let mut base = git.commit_of(&dir, pull.base())?;
        if let (None, Some(merge)) = (&base, pull.merge_commit()) {
            base = git.parent_of(&dir, merge)?;
        }
        let base = base.unwrap_or_else(|| pull.head().to_owned());
        Ok((pull, base))
    }

    /// What GitHub's checks said about `commit`.
    fn checks(&self, commit: &str) -> Result<(), Stop> {
        let mut found = Vec::new();
        for page in 1.. {
            let asked = Page::CheckRuns(commit, page);
            let runs: CheckRuns = self.ask(|github| github.one(asked))?;
            found.extend(runs.check_runs().iter().map(Check::status));
            if runs.check_runs().len() < Page::length() {
                break;
            }
        }
        let marks: Marks = self.ask(|github| github.one(Page::Statuses(commit)))?;
        found.extend(marks.statuses());
        self.still_wanted()?;
        let fit = found.iter().filter(|status| status.fault().is_none());
        for status in fit {
            let store = self.state.store();
            statuses::set(store, self.repo.id(), commit, status, "GitHub")?;
        }
        Ok(())
    }
}
