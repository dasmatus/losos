//! Closing the pull requests that another one, or a commit, replaces.

use super::Pulls;
use crate::forge::db::{Issue, Repo, Said, User};
use crate::forge::server::State;
use losos_forge_core::pulls::Replacement;
use losos_forge_core::tracker::refs::{Reference, Target};

impl Pulls<'_> {
    /// Close `pull` as `closer`, keeping the commits it was closed at.
    pub(super) fn close(&self, pull: &Issue, closer: &User) -> anyhow::Result<()> {
        let ends = self.ends(pull)?;
        self.state()
            .store()
            .set_closed(pull.id(), true, ends.both())?;
        self.state().store().stop_auto_merge(pull.id())?;
        self.notify("closed", pull, closer.login());
        Ok(())
    }

    /// Keep which pull requests `pull` says it replaces, now that `writer`
    /// has written its text. A name that stays keeps who wrote it first, so
    /// that mending a typo gives nobody a right they lack.
    pub(super) fn keep_replacements(&self, pull: &Issue, writer: &User) -> anyhow::Result<()> {
        let store = self.state().store();
        let before = store.replacements(pull.id())?;
        let mut said: Vec<(i64, i64)> = Vec::new();
        for reference in Reference::of_pull(pull.title(), pull.body(), None) {
            let Some(old) = Replaced::named(self.state(), self.repo(), &reference)? else {
                continue;
            };
            let id = old.pull.id();
            if id == pull.id() || said.iter().any(|(had, _)| *had == id) {
                continue;
            }
            let first = before.iter().find(|had| had.replaced_id() == id);
            said.push((id, first.map_or(writer.id(), Said::writer_id)));
        }
        store.set_replacements(pull.id(), &said)
    }
}

/// A pull request that is, or is to be, replaced.
#[derive(losos_fields::Fields)]
#[fields(get, new)]
pub(crate) struct Replaced {
    repo: Repo,
    pull: Issue,
}

impl Replaced {
    /// The pull request `reference`, written in `repo`, says is replaced.
    pub(crate) fn named(
        state: &State,
        repo: &Repo,
        reference: &Reference,
    ) -> anyhow::Result<Option<Replaced>> {
        if !reference.replaces() {
            return Ok(None);
        }
        let (repo, number) = match reference.target() {
            Target::Key(..) => return Ok(None),
            Target::Local(number) => (Some(repo.clone()), *number),
            Target::Repo(owner, name, number) => (state.store().repo(owner, name)?, *number),
        };
        match repo {
            Some(repo) => Self::at(state, repo, number),
            None => Ok(None),
        }
    }

    /// Pull request `number` of `repo`.
    pub(crate) fn at(state: &State, repo: Repo, number: i64) -> anyhow::Result<Option<Replaced>> {
        let pull = state.store().issue(repo.id(), number)?;
        Ok(pull
            .filter(Issue::is_pull)
            .map(|pull| Replaced::new(repo, pull)))
    }

    /// Whether `user` may have it closed in favour of another one.
    pub(crate) fn may_go(&self, state: &State, user: &User) -> anyhow::Result<bool> {
        Pulls::new(state, &self.repo).may_replace(&self.pull, user)
    }

    /// Close it as `closer`, with a comment that links to `with` in the
    /// repository `by`; `false` when it was closed already.
    pub(crate) fn close(
        &self,
        state: &State,
        closer: &User,
        (by, with): (&Repo, &Replacement),
    ) -> anyhow::Result<bool> {
        if self.pull.closed() {
            return Ok(false);
        }
        let words = with.comment(&self.repo, by);
        state
            .store()
            .add_comment(self.pull.id(), closer.id(), &words)?;
        Pulls::new(state, &self.repo).close(&self.pull, closer)?;
        tracing::info!(
            repo = format!("{}/{}", self.repo.owner(), self.repo.name()),
            number = self.pull.number(),
            "closed a replaced pull request"
        );
        Ok(true)
    }
}
