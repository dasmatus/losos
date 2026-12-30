//! What a merged pull request finishes: the issues it said it closes, and
//! the pull requests it said it replaces.

use super::resolve::Resolve;
use crate::forge::auth::Caller;
use crate::forge::db::{Issue, Permission, Repo, User};
use crate::forge::pulls::Replaced;
use crate::forge::server::State;
use crate::forge::tracker::store::Actor;
use losos_forge_core::pulls::Replacement;

/// One merged pull request.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub(super) struct Merged<'a> {
    state: &'a State,
    repo: &'a Repo,
    pull: &'a Issue,
}

impl Merged<'_> {
    /// Close what it finishes, in the name of whoever merged it, or of its
    /// author when a push did.
    pub(super) fn settle(&self, author: &User) -> anyhow::Result<()> {
        let merger = match self.pull.merged_by().as_deref() {
            Some(login) => self.state.store().user(login)?,
            None => None,
        };
        let merger = merger.as_ref().unwrap_or(author);
        self.close_issues(&Actor::of(merger))?;
        self.close_replaced(merger)
    }

    fn close_issues(&self, merger: &Actor) -> anyhow::Result<()> {
        let (store, number) = (self.state.store(), self.pull.number());
        for id in store.closed_by_pull(self.repo.id(), number)? {
            let Some(ticket) = store.ticket_by_id(id)? else {
                continue;
            };
            if super::close(self.state, &ticket, merger)? {
                tracing::info!(
                    issue = ticket.key().as_str(),
                    pull = number,
                    "a merged pull request closed an issue"
                );
            }
        }
        Ok(())
    }

    /// Close each one that whoever wrote `Replaces` may replace, and the
    /// issue made for it.
    fn close_replaced(&self, merger: &User) -> anyhow::Result<()> {
        let store = self.state.store();
        let with = Replacement::Pull(self.pull.number());
        for said in store.replacements(self.pull.id())? {
            let (repo, writer) = (
                store.repo_by_id(said.repo_id())?,
                store.user_by_id(said.writer_id())?,
            );
            let (Some(repo), Some(writer)) = (repo, writer) else {
                continue;
            };
            let Some(old) = Replaced::at(self.state, repo, said.number())? else {
                continue;
            };
            if !old.may_go(self.state, &writer)?
                || !old.close(self.state, merger, (self.repo, &with))?
            {
                continue;
            }
            let made = Resolve::made_for_pull(self.state, old.repo(), said.number())?;
            let caller = Caller::person(writer);
            if let Some((ticket, held)) = Resolve::readable(self.state, made, &caller)? {
                if held >= Permission::Write {
                    super::close(self.state, &ticket, &Actor::of(merger))?;
                }
            }
        }
        Ok(())
    }
}
