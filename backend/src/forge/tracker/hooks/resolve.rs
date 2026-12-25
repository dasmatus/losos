//! The issues a commit message names.

use crate::forge::auth::Caller;
use crate::forge::db::Permission;
use crate::forge::db::Repo;
use crate::forge::server::State;
use losos_forge_core::tracker::records::Ticket;
use losos_forge_core::tracker::refs::Target;

/// The issues a commit message names.
pub(super) struct Resolve;

impl Resolve {
    /// The issue a reference names, if the person may see it.
    pub(super) fn resolve(
        state: &State,
        repo: &Repo,
        target: &Target,
        caller: &Caller,
    ) -> anyhow::Result<Option<(Ticket, Permission)>> {
        let ticket = match target {
            Target::Key(k, n) => state.store().ticket(k, *n)?,
            Target::Local(n) => state.store().ticket_of_repo(repo.id(), *n)?,
            Target::Repo(o, name, n) => match state.store().repo(o, name)? {
                Some(other) => state.store().ticket_of_repo(other.id(), *n)?,
                None => None,
            },
        };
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
