//! A project's workflow: the states it starts with, which one a pull
//! request moves an issue to, and the times a state gives a new issue.

use super::records::WorkflowState;
use super::Category;
use alloc::string::{String, ToString};

/// A state of the workflow a new project starts with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StartState {
    pub name: &'static str,
    pub category: Category,
    pub color: &'static str,
}

impl StartState {
    fn new(name: &'static str, category: Category, color: &'static str) -> StartState {
        StartState {
            name,
            category,
            color,
        }
    }

    /// The whole workflow, in order.
    #[must_use]
    pub fn all() -> [StartState; 6] {
        [
            Self::new("Backlog", Category::Backlog, "#94a3b8"),
            Self::new("Todo", Category::Unstarted, "#64748b"),
            Self::new("In Progress", Category::Started, "#eab308"),
            Self::new("In Review", Category::Started, "#22c55e"),
            Self::new("Done", Category::Done, "#6366f1"),
            Self::new("Canceled", Category::Canceled, "#9ca3af"),
        ]
    }
}

impl WorkflowState {
    /// The first state of `category` in a workflow.
    #[must_use]
    pub fn first(flow: &[WorkflowState], category: Category) -> Option<&WorkflowState> {
        flow.iter().find(|s| s.category == category)
    }

    /// Where an issue with an open pull request goes: In Review, or the
    /// workflow's first started state without one.
    #[must_use]
    pub fn review(flow: &[WorkflowState]) -> Option<&WorkflowState> {
        flow.iter()
            .find(|s| s.category == Category::Started && s.name.eq_ignore_ascii_case("in review"))
            .or_else(|| Self::first(flow, Category::Started))
    }
}

/// When an issue made at a time, in a category, was started and ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stamps {
    pub started: Option<String>,
    pub completed: Option<String>,
    pub canceled: Option<String>,
}

impl Stamps {
    #[must_use]
    pub fn new(category: Category, at: &str) -> Stamps {
        let when = |want: Category| (category == want).then(|| at.to_string());
        Stamps {
            started: when(Category::Started),
            completed: when(Category::Done),
            canceled: when(Category::Canceled),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec::Vec;

    fn flow() -> Vec<WorkflowState> {
        (1..)
            .zip(StartState::all())
            .map(|(id, state)| WorkflowState {
                id,
                project_id: 1,
                name: state.name.into(),
                category: state.category,
                color: state.color.into(),
                position: id,
            })
            .collect()
    }

    #[test]
    fn a_pull_request_goes_to_review_or_what_is_started() {
        let mut flow = flow();
        assert_eq!(WorkflowState::review(&flow).unwrap().name, "In Review");
        flow.retain(|s| s.name != "In Review");
        assert_eq!(WorkflowState::review(&flow).unwrap().name, "In Progress");
        flow.retain(|s| s.category != Category::Started);
        assert_eq!(WorkflowState::review(&flow), None);
    }

    #[test]
    fn a_new_issue_is_stamped_for_its_category_only() {
        let done = Stamps::new(Category::Done, "now");
        assert_eq!(done.completed.as_deref(), Some("now"));
        assert_eq!((done.started, done.canceled), (None, None));
        assert_eq!(Stamps::new(Category::Backlog, "now").completed, None);
    }
}
