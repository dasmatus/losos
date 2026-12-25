//! The fields of an issue as a person asks for them, each checked, with
//! the sentence they read when it is refused.

use super::records::{Label, WorkflowState};
use super::{Category, Day, Priority};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// The checks of a new issue's or a change's fields.
pub struct Asked;

impl Asked {
    /// A title, trimmed.
    ///
    /// # Errors
    /// When it is empty or over 255 characters.
    pub fn title(title: &str) -> Result<String, String> {
        let title = title.trim();
        if title.is_empty() {
            return Err("An issue needs a title.".to_string());
        }
        if title.chars().count() > 255 {
            return Err("A title is at most 255 characters.".to_string());
        }
        Ok(title.to_string())
    }

    /// A description.
    ///
    /// # Errors
    /// When it is over 200,000 bytes.
    pub fn body(body: &str) -> Result<String, String> {
        if body.len() > 200_000 {
            return Err("The description is too long.".to_string());
        }
        Ok(body.to_string())
    }

    /// A state of the project's workflow, by id, or else the first of a
    /// category; `None` when neither is asked for.
    ///
    /// # Errors
    /// When the workflow has no such state.
    pub fn state(
        flow: &[WorkflowState],
        state: Option<i64>,
        category: Option<&str>,
    ) -> Result<Option<i64>, String> {
        if let Some(id) = state {
            if !flow.iter().any(|w| w.id == id) {
                return Err("That state is not in this project's workflow.".to_string());
            }
            return Ok(Some(id));
        }
        let Some(name) = category else {
            return Ok(None);
        };
        let category =
            Category::parse(name).ok_or_else(|| format!("\"{name}\" is not a category."))?;
        WorkflowState::first(flow, category)
            .map(|w| Some(w.id))
            .ok_or_else(|| "This project's workflow has no such state.".to_string())
    }

    /// A priority.
    ///
    /// # Errors
    /// When it is not 0 to 4.
    pub fn priority(priority: i64) -> Result<i64, String> {
        if Priority::valid(priority) {
            Ok(priority)
        } else {
            Err("A priority is 0 (none) to 4 (low).".to_string())
        }
    }

    /// An estimate, or none.
    ///
    /// # Errors
    /// When it is not 0 to 1000 points.
    pub fn estimate(points: Option<i64>) -> Result<Option<i64>, String> {
        if points.is_some_and(|e| !(0..=1000).contains(&e)) {
            return Err("An estimate is 0 to 1000 points.".to_string());
        }
        Ok(points)
    }

    /// A due date, or none.
    ///
    /// # Errors
    /// When it is not a day.
    pub fn due(day: Option<&str>) -> Result<Option<String>, String> {
        if day.is_some_and(|d| !Day::valid(d)) {
            return Err("A due date is a day, YYYY-MM-DD.".to_string());
        }
        Ok(day.map(ToString::to_string))
    }

    /// A label's name, trimmed.
    ///
    /// # Errors
    /// When it is not 1 to 50 characters.
    pub fn label(name: &str) -> Result<&str, String> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 50 {
            return Err("A label is 1 to 50 characters.".to_string());
        }
        Ok(name)
    }

    /// The ids of the labels to take off. Removing a label the project
    /// lacks removes nothing.
    #[must_use]
    pub fn removed(known: &[Label], names: &[String]) -> Vec<i64> {
        names
            .iter()
            .filter_map(|name| {
                known
                    .iter()
                    .find(|label| label.name.eq_ignore_ascii_case(name))
                    .map(|label| label.id)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;
