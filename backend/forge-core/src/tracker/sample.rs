//! Records the tests of requests and pages start from.

use super::records::{Comment, Ticket, WorkflowState};
use super::Category;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

pub(super) struct Sample;

impl Sample {
    pub(super) fn state(id: i64, category: Category) -> WorkflowState {
        WorkflowState::build()
            .id(id)
            .project_id(1)
            .name(category.as_str().into())
            .category(category)
            .color(String::new())
            .position(id)
            .done()
    }

    /// `LOS-<id>`, in Todo, given to nobody.
    pub(super) fn ticket(id: i64) -> Ticket {
        Ticket::build()
            .id(id)
            .project_id(1)
            .key(format!("LOS-{id}"))
            .number(id)
            .title(format!("Issue {id}"))
            .body(String::new())
            .state(Self::state(2, Category::Unstarted))
            .priority(0)
            .estimate(None)
            .assignee(None)
            .creator("matus".into())
            .cycle_id(None)
            .parent_id(None)
            .parent_key(None)
            .due(None)
            .sort(0.0)
            .repo(None)
            .issue_id(None)
            .labels(Vec::new())
            .comments(0)
            .children(0)
            .children_closed(0)
            .created(String::new())
            .updated(String::new())
            .started_at(None)
            .completed_at(None)
            .canceled_at(None)
            .done()
    }

    pub(super) fn comment(id: i64, body: &str) -> Comment {
        Comment::build()
            .id(id)
            .author("eva".into())
            .body(body.into())
            .created(String::new())
            .updated(String::new())
            .done()
    }
}
