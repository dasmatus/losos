//! What a report must not carry: the box's name and everyone on it. A report
//! is public once it is sent, so one is written only when the box could say
//! whose names to take out.

use crate::model::people_names;
use alloc::{borrow::ToOwned, string::String, vec, vec::Vec};
use serde_json::Value;

/// The names a report's text is cleaned of.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(names(names), take(names))]
pub struct PrivateNames(Vec<String>);

/// Why there are none to clean a report with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unknown;

impl Unknown {
    /// What the owner reads in place of the report.
    #[must_use]
    pub fn message(self) -> &'static str {
        "The box could not look up whose names to take out, so it wrote no report. Try again in a moment."
    }
}

impl PrivateNames {
    /// The box's name and the people in `GET /api/people`'s status and body.
    ///
    /// # Errors
    ///
    /// [`Unknown`] when the box has no name or did not list its people.
    pub fn from_answers(host_name: &str, people: Option<(u16, &Value)>) -> Result<Self, Unknown> {
        let host_name = host_name.trim();
        match people {
            Some((200, answer)) if answer["people"].is_array() && !host_name.is_empty() => {
                let mut names = vec![host_name.to_owned()];
                names.extend(people_names(answer));
                Ok(Self(names))
            }
            _ => Err(Unknown),
        }
    }
}

#[cfg(test)]
mod tests;
