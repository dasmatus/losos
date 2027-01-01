//! One import, step by step. What each kind of site is asked is beside.

use super::again::Again;
use super::forge::Forge;
use super::under_way::Going;
use super::Stop;
use crate::forge::db::{Repo, Rows};
use crate::forge::server::State;
use crate::forge::{statuses, tracker};
use losos_forge_core::import::{Asked, Listed, Phase, Site, Trouble};
use losos_forge_core::status::NewStatus;
use serde::de::DeserializeOwned;
use std::path::PathBuf;

mod bases;
mod bitbucket;
mod github;
mod gitlab;

#[derive(losos_fields::Fields)]
#[fields(new)]
pub(super) struct Work<'a> {
    state: &'a State,
    repo: &'a Repo,
    forge: &'a Forge,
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
                tracing::error!(error = ?error, "an import broke");
                store.stop_import(self.repo.id(), Trouble::Box)
            }
        };
        if let Err(error) = kept {
            tracing::error!(error = ?error, "how an import went was not kept");
        }
    }

    fn steps(&self) -> Result<(), Stop> {
        let source = self.forge.source();
        let mut rows = Rows::new(self.state.store(), self.repo.id(), source);
        self.begin(Phase::Code)?;
        if let Some(bundle) = self.ask(Forge::code)? {
            self.still_wanted()?;
            self.state.git().take_bundle(&self.dir(), bundle)?;
        }
        match source.site() {
            Site::Github | Site::Forgejo => self.github(&mut rows)?,
            Site::Gitlab => self.gitlab(&mut rows)?,
            Site::Bitbucket => self.bitbucket(&mut rows)?,
            Site::Git => return Ok(()),
        }
        tracker::adopt::adopt_repo_issues(self.state.store())?;
        Ok(())
    }

    fn begin(&self, phase: Phase) -> Result<(), Stop> {
        self.still_wanted()?;
        Ok(self.state.store().set_import(self.repo.id(), phase)?)
    }

    /// Asked before every write, since a site may take minutes to answer.
    fn still_wanted(&self) -> Result<(), Stop> {
        if self.going.is_called_off() {
            return Err(Stop::CalledOff);
        }
        Ok(())
    }

    /// One question to the site, asked again when no answer comes.
    fn ask<T>(&self, question: impl Fn(&Forge) -> Result<T, Trouble>) -> Result<T, Stop> {
        Again::new(self.going, self.forge.patience()).ask(|| question(self.forge))
    }

    /// The answer to a question about a part that a repository can be
    /// without, `None` when this one is.
    fn part<T>(&self, question: impl Fn(&Forge) -> Result<T, Trouble>) -> Result<Option<T>, Stop> {
        match self.ask(question) {
            Err(Stop::Said(why)) if why.leaves_the_rest(self.forge.has_token()) => Ok(None),
            answer => answer.map(Some),
        }
    }

    /// Every page of a list, one after another. `false` when the
    /// repository has no such list.
    fn pages<T: DeserializeOwned, P: Asked>(
        &self,
        page: impl Fn(usize) -> P,
        mut keep: impl FnMut(Vec<T>) -> Result<(), Stop>,
    ) -> Result<bool, Stop> {
        for number in 1.. {
            let asked = page(number);
            let listed: Option<Listed<T>> = self.part(|forge| forge.list(&asked))?;
            let Some(listed) = listed else {
                return Ok(false);
            };
            let more = listed.more();
            self.still_wanted()?;
            keep(listed.into_entries())?;
            if !more {
                break;
            }
        }
        Ok(true)
    }

    fn dir(&self) -> PathBuf {
        let (owner, name) = (self.repo.owner(), self.repo.name());
        self.state.config().repo_path(owner, name)
    }

    /// What the site's checks said about `commit`.
    fn keep_checks(&self, commit: &str, found: &[NewStatus]) -> Result<(), Stop> {
        self.still_wanted()?;
        let called = Site::called(self.forge.source().host());
        for status in found.iter().filter(|status| status.fault().is_none()) {
            let store = self.state.store();
            statuses::set(store, self.repo.id(), commit, status, called)?;
        }
        Ok(())
    }
}
