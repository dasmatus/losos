//! A new issue, from the change that fills it in.

use crate::tracker::records::{Change, NewTicket};

impl NewTicket {
    /// The issue `change` describes, numbered in `repo_id` too.
    #[must_use]
    pub fn from_change(change: &Change, repo_id: Option<i64>) -> NewTicket {
        let mut labels = change.labels().clone().unwrap_or_default();
        labels.extend(change.add_labels());
        NewTicket::build()
            .title(change.title().clone().unwrap_or_default())
            .body(change.body().clone().unwrap_or_default())
            .state_id(change.state_id())
            .priority(change.priority().unwrap_or(0))
            .estimate(change.estimate().value().copied())
            .assignee_id(change.assignee_id().value().copied())
            .labels(labels)
            .cycle_id(change.cycle_id().value().copied())
            .parent_id(change.parent_id().value().copied())
            .due(change.due().value().cloned())
            .repo_id(repo_id)
            .done()
    }
}

#[cfg(test)]
mod tests;
