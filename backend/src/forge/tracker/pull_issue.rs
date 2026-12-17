//! An issue for every pull request.
//!
//! A pull request that names no issue when it is opened gets one, in its
//! repository's project: titled like it, In Review, linked to it and closed
//! when it merges. So every piece of work shows on the issues and boards.

use super::store::{Actor, Mention, NewTicket, Project, Ticket};
use super::Category;
use crate::forge::auth::Caller;
use crate::forge::db::{Issue, Permission, Repo};
use crate::forge::server::State;

/// One opened pull request and the person who opened it.
pub struct PullIssue<'a> {
    pub state: &'a State,
    pub repo: &'a Repo,
    pub pull: &'a Issue,
    pub caller: &'a Caller,
    pub actor: &'a Actor,
}

impl PullIssue<'_> {
    /// Make the issue, unless the author may not write the project's
    /// issues. Returns the issue made.
    pub(crate) fn open(&self) -> anyhow::Result<Option<Ticket>> {
        let Some(project) = self.project()? else {
            return Ok(None);
        };
        if self.state.store.project_permission(self.caller, &project)? < Permission::Write {
            return Ok(None);
        }
        let number = self.pull.number;
        let new = NewTicket {
            title: self.pull.title.clone(),
            body: format!("Made for pull request #{number}."),
            state_id: self.review_state(project.id)?,
            priority: 0,
            estimate: None,
            assignee_id: None,
            labels: Vec::new(),
            cycle_id: None,
            parent_id: None,
            due: None,
            repo_id: Some(self.repo.id),
        };
        let store = &self.state.store;
        let ticket = store.create_ticket(project.id, &new, self.actor)?;
        store.add_link(
            ticket.id,
            self.repo.id,
            &Mention {
                kind: "pull",
                target: &number.to_string(),
                title: &self.pull.title,
                closes: true,
            },
            self.actor,
        )?;
        super::announce(store, &ticket, "opened", &self.actor.name);
        Ok(Some(ticket))
    }

    /// The repository's project, made for it when the author may write
    /// the repository and it has none yet.
    fn project(&self) -> anyhow::Result<Option<Project>> {
        let store = &self.state.store;
        if let Some(p) = store.project_of_repo(self.repo.id)? {
            return Ok(Some(p));
        }
        if self.caller.permission(store, self.repo)? < Permission::Write {
            return Ok(None);
        }
        super::adopt::project_for_repo(store, self.repo).map(Some)
    }

    /// In Review, or the project's first started state without one.
    fn review_state(&self, project_id: i64) -> anyhow::Result<Option<i64>> {
        let flow = self.state.store.workflow(project_id)?;
        let started = |s: &&super::store::WorkflowState| s.category == Category::Started;
        let review = flow
            .iter()
            .filter(started)
            .find(|s| s.name.eq_ignore_ascii_case("in review"))
            .or_else(|| flow.iter().find(started));
        Ok(review.map(|s| s.id))
    }
}
