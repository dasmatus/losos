//! Projects, their people and how many issues are theirs.

use super::Issues;
use crate::records::{Permission, Repo, User};
use crate::tracker::records::{Cycle, Label, Project, Ticket, WorkflowState};
use crate::tracker::Category;
use alloc::string::String;
use alloc::vec::Vec;
use serde_json::{json, Value};

/// What a project is shown with.
pub struct ProjectPage {
    repos: Vec<Repo>,
    permission: Permission,
    states: Vec<WorkflowState>,
    labels: Vec<Label>,
    cycles: Vec<Cycle>,
}

impl ProjectPage {
    #[must_use]
    pub fn new(
        repos: Vec<Repo>,
        permission: Permission,
        states: Vec<WorkflowState>,
        labels: Vec<Label>,
        cycles: Vec<Cycle>,
    ) -> ProjectPage {
        ProjectPage {
            repos,
            permission,
            states,
            labels,
            cycles,
        }
    }

    #[must_use]
    pub fn show(&self, project: &Project) -> Value {
        let repos: Vec<Value> = self
            .repos
            .iter()
            .map(|repo| {
                json!({
                    "owner": repo.owner(), "name": repo.name(),
                    "defaultBranch": repo.default_branch(),
                })
            })
            .collect();
        let mut answer = Issues::value(project);
        answer["repos"] = json!(repos);
        answer["permission"] = json!(self.permission.as_str());
        answer["states"] = json!(self.states);
        answer["labels"] = json!(self.labels);
        answer["cycles"] = json!(self.cycles);
        answer
    }
}

/// The counts and lists drawn beside projects.
pub struct Projects;

impl Projects {
    /// How many of `tickets` are the project's, open and started.
    #[must_use]
    pub fn counts(project: i64, tickets: &[Ticket]) -> Value {
        let own = || {
            tickets
                .iter()
                .filter(|ticket| ticket.project_id() == project)
        };
        json!({
            "total": own().count(),
            "open": own().filter(|ticket| !ticket.state().category().closed()).count(),
            "started": own()
                .filter(|ticket| ticket.state().category() == Category::Started)
                .count(),
        })
    }

    /// How many open issues are given to `login`.
    #[must_use]
    pub fn assigned(login: &str, tickets: &[Ticket]) -> usize {
        tickets
            .iter()
            .filter(|ticket| {
                ticket.assignee().as_deref() == Some(login) && !ticket.state().category().closed()
            })
            .count()
    }

    /// People one may give an issue to: the box's accounts that are people.
    #[must_use]
    pub fn people(users: &[User]) -> Vec<Value> {
        users
            .iter()
            .filter(|user| !user.is_bot())
            .map(|user| json!({ "login": user.login(), "fullName": user.full_name() }))
            .collect()
    }

    /// The members of a project, by login.
    #[must_use]
    pub fn members(members: &[(String, Permission)]) -> Vec<Value> {
        members
            .iter()
            .map(|(login, role)| json!({ "login": login, "role": role.as_str() }))
            .collect()
    }
}

#[cfg(test)]
mod tests;
