//! A new issue, a change to one, and who made it.

use crate::records::User;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// A new issue.
#[derive(Debug, Clone, Default)]
pub struct NewTicket {
    pub title: String,
    pub body: String,
    /// `None`: the project's first state of its first category with one,
    /// Todo for a new project.
    pub state_id: Option<i64>,
    pub priority: i64,
    pub estimate: Option<i64>,
    pub assignee_id: Option<i64>,
    pub labels: Vec<i64>,
    pub cycle_id: Option<i64>,
    pub parent_id: Option<i64>,
    pub due: Option<String>,
    /// Also give it the next number of this repository.
    pub repo_id: Option<i64>,
}

impl NewTicket {
    /// The issue made for a pull request that names none.
    #[must_use]
    pub fn for_pull(number: i64, title: &str, state_id: Option<i64>, repo_id: i64) -> NewTicket {
        NewTicket {
            title: title.to_string(),
            body: format!("Made for pull request #{number}."),
            state_id,
            repo_id: Some(repo_id),
            ..NewTicket::default()
        }
    }
}

/// What a change sets; `None` leaves a field, `Some(None)` clears it.
#[derive(Debug, Clone, Default)]
pub struct Change {
    pub title: Option<String>,
    pub body: Option<String>,
    pub state_id: Option<i64>,
    pub priority: Option<i64>,
    pub estimate: Option<Option<i64>>,
    pub assignee_id: Option<Option<i64>>,
    pub cycle_id: Option<Option<i64>>,
    pub parent_id: Option<Option<i64>>,
    pub due: Option<Option<String>>,
    pub sort: Option<f64>,
    /// The whole set, replacing what it had.
    pub labels: Option<Vec<i64>>,
    pub add_labels: Vec<i64>,
    pub remove_labels: Vec<i64>,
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
            && self.estimate.is_none()
            && self.assignee_id.is_none()
            && self.cycle_id.is_none()
            && self.parent_id.is_none()
            && self.due.is_none()
            && self.sort.is_none()
            && self.labels.is_none()
            && self.add_labels.is_empty()
            && self.remove_labels.is_empty()
    }
}

/// Who did it: an account, or a name (a commit's author, "LosOS Repos").
#[derive(Debug, Clone)]
pub struct Actor {
    pub id: Option<i64>,
    pub name: String,
}

impl Actor {
    #[must_use]
    pub fn of(user: &User) -> Actor {
        Actor {
            id: Some(user.id),
            name: user.login.clone(),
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
