//! A project's workflow: the states it starts with, which one a pull
//! request moves an issue to, and the times a state gives a new issue.

use super::records::WorkflowState;
use super::Category;
use alloc::string::{String, ToString};

/// A state of the workflow a new project starts with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(name, color), copy(category))]
pub struct StartState {
    name: &'static str,
    category: Category,
    color: &'static str,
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
        flow.iter().find(|s| s.category() == category)
    }

    /// Where an issue with an open pull request goes: In Review, or the
    /// workflow's first started state without one.
    #[must_use]
    pub fn review(flow: &[WorkflowState]) -> Option<&WorkflowState> {
        flow.iter()
            .find(|s| {
                s.category() == Category::Started && s.name().eq_ignore_ascii_case("in review")
            })
            .or_else(|| Self::first(flow, Category::Started))
    }
}

/// When an issue made at a time, in a category, was started and ended.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct Stamps {
    started: Option<String>,
    completed: Option<String>,
    canceled: Option<String>,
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
mod tests;
