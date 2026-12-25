//! One line of a person's own text.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;

use super::Limit;

/// Checks a line of text.
#[derive(Debug, Clone, Copy)]
pub struct Line;

impl Line {
    /// `value` trimmed, with at most `limit` characters. `what` names it in
    /// the refusal.
    /// # Errors
    /// The sentence saying it is too long or not one line.
    pub fn checked(value: &str, limit: Limit, what: &str) -> Result<String, String> {
        let value = value.trim();
        let most = limit.size();
        if value.chars().count() > most {
            return Err(format!("{what} are at most {most} characters"));
        }
        if value.chars().any(char::is_control) {
            return Err(format!("{what} are one line of text"));
        }
        Ok(value.to_owned())
    }
}
