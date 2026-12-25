//! The workflow of a project made from a board: its columns, and what every
//! workflow needs besides.

use super::Column;
use crate::tracker::{Category, StartState};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// A state to make for the project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedState {
    pub name: String,
    pub category: Category,
    pub color: &'static str,
    pub position: i64,
}

impl PlannedState {
    /// A state for each column, in their order, and after them the states
    /// the board had none for.
    #[must_use]
    pub fn of_columns(columns: &[Column]) -> Vec<PlannedState> {
        let mut out: Vec<PlannedState> = Vec::new();
        for (position, column) in (0..).zip(columns) {
            let mut name = column.title.trim().to_string();
            if name.is_empty() || Self::has_name(&out, &name) {
                name = format!(
                    "{} {}",
                    if name.is_empty() { "Column" } else { &name },
                    position + 1
                );
            }
            out.push(PlannedState {
                name,
                category: column.category(position == 0),
                color: "",
                position,
            });
        }
        // Every workflow can finish and drop an issue.
        for state in StartState::all() {
            let wanted = matches!(
                state.category,
                Category::Unstarted | Category::Done | Category::Canceled
            );
            if wanted
                && !out.iter().any(|s| s.category == state.category)
                && !Self::has_name(&out, state.name)
            {
                out.push(PlannedState {
                    name: state.name.to_string(),
                    category: state.category,
                    color: state.color,
                    position: 100 + i64::try_from(out.len()).unwrap_or(0),
                });
            }
        }
        out
    }

    fn has_name(states: &[PlannedState], name: &str) -> bool {
        states.iter().any(|s| s.name.eq_ignore_ascii_case(name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_come_first_and_what_is_missing_after() {
        let columns: Vec<Column> = ["To do", "Doing", "doing", " "]
            .into_iter()
            .map(|title| Column {
                id: 1,
                title: title.into(),
                state: None,
            })
            .collect();
        let plan = PlannedState::of_columns(&columns);
        let seen: Vec<(&str, Category, i64)> = plan
            .iter()
            .map(|s| (s.name.as_str(), s.category, s.position))
            .collect();
        assert_eq!(
            seen,
            [
                ("To do", Category::Unstarted, 0),
                ("Doing", Category::Started, 1),
                ("doing 3", Category::Started, 2),
                ("Column 4", Category::Started, 3),
                ("Done", Category::Done, 104),
                ("Canceled", Category::Canceled, 105),
            ]
        );
        assert_eq!((plan[0].color, plan[5].color), ("", "#9ca3af"));
    }
}
