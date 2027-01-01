//! A new issue, a change to one, and who made it.

use crate::records::User;
use crate::tracker::Patch;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// A new issue.
#[derive(Debug, Clone, Default, losos_fields::Fields)]
#[fields(
    get,
    with(title, body, state_id, assignee_id, labels, parent_id, due, repo_id),
    build
)]
pub struct NewTicket {
    title: String,
    body: String,
    /// `None`: the project's first state of its first category with one,
    /// Todo for a new project.
    state_id: Option<i64>,
    priority: i64,
    estimate: Option<i64>,
    assignee_id: Option<i64>,
    labels: Vec<i64>,
    cycle_id: Option<i64>,
    parent_id: Option<i64>,
    due: Option<String>,
    /// Also give it the next number of this repository.
    repo_id: Option<i64>,
}

impl NewTicket {
    /// The issue made for a pull request that names none. It takes no
    /// number of the repository, so that those are the pull requests'.
    #[must_use]
    pub fn for_pull(number: i64, title: &str, state_id: Option<i64>) -> NewTicket {
        NewTicket {
            title: title.to_string(),
            body: Self::pull_words(number),
            state_id,
            ..NewTicket::default()
        }
    }

    /// What the issue made for pull request `number` says, which tells it
    /// from an issue a person wrote.
    #[must_use]
    pub fn pull_words(number: i64) -> String {
        format!("Made for pull request #{number}.")
    }
}

/// What a change sets; `None` and `Keep` leave a field alone.
#[derive(Debug, Clone, Default, losos_fields::Fields)]
#[fields(
    get,
    set,
    with(
        title,
        state_id,
        priority,
        assignee_id,
        parent_id,
        due,
        sort,
        labels,
        add_labels,
        remove_labels
    )
)]
pub struct Change {
    title: Option<String>,
    body: Option<String>,
    state_id: Option<i64>,
    priority: Option<i64>,
    estimate: Patch<i64>,
    assignee_id: Patch<i64>,
    cycle_id: Patch<i64>,
    parent_id: Patch<i64>,
    due: Patch<String>,
    sort: Option<f64>,
    /// The whole set, replacing what it had.
    labels: Option<Vec<i64>>,
    add_labels: Vec<i64>,
    remove_labels: Vec<i64>,
}

impl Change {
    /// A move to another state and nothing else.
    #[must_use]
    pub fn to_state(state_id: i64) -> Change {
        Change {
            state_id: Some(state_id),
            ..Change::default()
        }
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.title.is_none()
            && self.body.is_none()
            && self.state_id.is_none()
            && self.priority.is_none()
            && self.estimate.is_kept()
            && self.assignee_id.is_kept()
            && self.cycle_id.is_kept()
            && self.parent_id.is_kept()
            && self.due.is_kept()
            && self.sort.is_none()
            && self.labels.is_none()
            && self.add_labels.is_empty()
            && self.remove_labels.is_empty()
    }
}

/// Who did it: an account, or a name (a commit's author, "LosOS Repos").
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(get, new)]
pub struct Actor {
    id: Option<i64>,
    name: String,
}

impl Actor {
    #[must_use]
    pub fn of(user: &User) -> Actor {
        Actor {
            id: Some(user.id()),
            name: user.login().clone(),
        }
    }
    #[must_use]
    pub fn named(name: &str) -> Actor {
        Actor {
            id: None,
            name: name.to_string(),
        }
    }
}
