//! The issues a commit message or a pull request names.

use crate::forge::auth::Caller;
use crate::forge::db::{Issue, Permission, Repo};
use crate::forge::pulls::Replaced;
use crate::forge::server::State;
use losos_forge_core::tracker::records::{NewTicket, Ticket};
use losos_forge_core::tracker::refs::{Reference, Target};
use serde_json::{json, Value};

/// The issues a commit message or a pull request names.
pub(crate) struct Resolve;

impl Resolve {
    /// The issue a reference names, if the person may see it. For a pull
    /// request that is replaced, it is the open issue made for it.
    pub(crate) fn resolve(
        state: &State,
        repo: &Repo,
        reference: &Reference,
        caller: &Caller,
    ) -> anyhow::Result<Option<(Ticket, Permission)>> {
        let (at, number) = match reference.target() {
            Target::Key(k, n) => {
                return Self::readable(state, state.store().ticket(k, *n)?, caller)
            }
            Target::Local(n) => (Some(repo.clone()), *n),
            Target::Repo(o, name, n) => (state.store().repo(o, name)?, *n),
        };
        let Some(at) = at else {
            return Ok(None);
        };
        let mut ticket = state.store().ticket_of_repo(at.id(), number)?;
        if let (None, Some(user)) = (&ticket, caller.user()) {
            let old = Replaced::named(state, repo, reference)?;
            if old.is_some_and(|old| old.may_go(state, user).unwrap_or(false)) {
                ticket = Self::made_for_pull(state, &at, number)?;
            }
        }
        Self::readable(state, ticket, caller)
    }

    /// The name the tracker has for `issue`, or null when `caller` may not
    /// see it there.
    pub(crate) fn key(state: &State, issue: &Issue, caller: &Caller) -> anyhow::Result<Value> {
        let found = state
            .store()
            .ticket_of_repo(issue.repo_id(), issue.number())?;
        let seen = Self::readable(state, found, caller)?;
        Ok(json!(seen.map(|(ticket, _)| ticket.key().clone())))
    }

    /// The issue made for pull request `number`, unless it is closed.
    pub(crate) fn made_for_pull(
        state: &State,
        repo: &Repo,
        number: i64,
    ) -> anyhow::Result<Option<Ticket>> {
        for id in state.store().closed_by_pull(repo.id(), number)? {
            let made = state.store().ticket_by_id(id)?.filter(|ticket| {
                *ticket.body() == NewTicket::pull_words(number)
                    && !ticket.state().category().closed()
            });
            if made.is_some() {
                return Ok(made);
            }
        }
        Ok(None)
    }

    /// `ticket` with what the person may do to it, if they may see it.
    pub(crate) fn readable(
        state: &State,
        ticket: Option<Ticket>,
        caller: &Caller,
    ) -> anyhow::Result<Option<(Ticket, Permission)>> {
        let Some(ticket) = ticket else {
            return Ok(None);
        };
        let Some(project) = state.store().project_by_id(ticket.project_id())? else {
            return Ok(None);
        };
        let p = state.store().project_permission(caller, &project)?;
        Ok((p >= Permission::Read).then_some((ticket, p)))
    }
}
