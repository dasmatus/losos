//! An issue for every pull request.
//!
//! A pull request that names no issue when it is opened gets one, in its
//! repository's project: titled like it, In Review, linked to it and closed
//! when it merges. So every piece of work shows on the issues and boards.

use super::store::{Actor, Mention, NewTicket, Project, Ticket, WorkflowState};
use crate::forge::auth::Caller;
use crate::forge::db::{Issue, Permission, Repo};
use crate::forge::server::State;

/// One opened pull request and the person who opened it.
#[derive(losos_fields::Fields)]
#[fields(build)]
pub struct PullIssue<'a> {
    state: &'a State,
    repo: &'a Repo,
    pull: &'a Issue,
    caller: &'a Caller,
    actor: &'a Actor,
}

impl PullIssue<'_> {
    /// Make the issue, unless the author may not write the project's
    /// issues. Returns the issue made.
    pub(crate) fn open(&self) -> anyhow::Result<Option<Ticket>> {
        let Some(project) = self.project()? else {
            return Ok(None);
        };
        if self
            .state
            .store()
            .project_permission(self.caller, &project)?
            < Permission::Write
        {
            return Ok(None);
        }
        let number = self.pull.number();
        let state_id = self.review_state(project.id())?;
        let new = NewTicket::for_pull(number, self.pull.title(), state_id, self.repo.id());
        let store = self.state.store();
        let ticket = store.create_ticket(project.id(), &new, self.actor)?;
        store.add_link(
            ticket.id(),
            self.repo.id(),
            &Mention::build()
                .kind("pull")
                .target(&number.to_string())
                .title(self.pull.title())
                .closes(true)
                .done(),
            self.actor,
        )?;
        super::announce(store, &ticket, "opened", self.actor.name());
        Ok(Some(ticket))
    }

    /// The repository's project, made for it when the author may write
    /// the repository and it has none yet.
    fn project(&self) -> anyhow::Result<Option<Project>> {
        let store = self.state.store();
        if let Some(p) = store.project_of_repo(self.repo.id())? {
            return Ok(Some(p));
        }
        if store.permission_of(self.caller, self.repo)? < Permission::Write {
            return Ok(None);
        }
        super::adopt::project_for_repo(store, self.repo).map(Some)
    }

    /// In Review, or the project's first started state without one.
    fn review_state(&self, project_id: i64) -> anyhow::Result<Option<i64>> {
        let flow = self.state.store().workflow(project_id)?;
        Ok(WorkflowState::review(&flow).map(WorkflowState::id))
    }
}
