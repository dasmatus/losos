//! A new issue, from the change that fills it in.

use crate::tracker::records::{Change, NewTicket};

impl NewTicket {
    /// The issue `change` describes, numbered in `repo_id` too.
    #[must_use]
    pub fn from_change(change: Change, repo_id: Option<i64>) -> NewTicket {
        let mut labels = change.labels.unwrap_or_default();
        labels.extend(change.add_labels);
        NewTicket {
            title: change.title.unwrap_or_default(),
            body: change.body.unwrap_or_default(),
            state_id: change.state_id,
            priority: change.priority.unwrap_or(0),
            estimate: change.estimate.flatten(),
            assignee_id: change.assignee_id.flatten(),
            labels,
            cycle_id: change.cycle_id.flatten(),
            parent_id: change.parent_id.flatten(),
            due: change.due.flatten(),
            repo_id,
        }
    }
}

#[cfg(test)]
mod tests;
