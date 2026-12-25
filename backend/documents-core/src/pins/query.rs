//! What a page may ask for: a folder's path or a search text.

use alloc::{
    format,
    string::{String, ToString},
};

use super::PinLimit;

/// A request the owner can fix by sending a different one; the HTTP layer
/// answers it as a 400 carrying the sentence.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, losos_fields::Fields)]
#[fields(names(reason), get, new)]
#[error("{0}")]
pub struct Invalid(String);

/// The two things a page sends, checked.
#[derive(Debug, Clone, Copy)]
pub struct Asked;

impl Asked {
    /// A path inside LosOS Cloud: from the top (`/`), no empty, `.` or `..`
    /// part, nothing that is not printable.
    /// # Errors
    /// When `path` is not one.
    pub fn path(path: &str) -> Result<(), Invalid> {
        if losos_names::cloud_path(path) {
            Ok(())
        } else {
            Err(Invalid("That is not a folder in LosOS Cloud.".to_string()))
        }
    }

    /// Search text: printable, at most [`PinLimit::QueryChars`]. `None` for
    /// none.
    /// # Errors
    /// When the text is too long or holds a control character.
    pub fn query(query: Option<&str>) -> Result<Option<String>, Invalid> {
        let Some(query) = query.map(str::trim).filter(|text| !text.is_empty()) else {
            return Ok(None);
        };
        let most = PinLimit::QueryChars.size();
        if query.chars().count() > most || query.chars().any(char::is_control) {
            return Err(Invalid(format!(
                "Search for {most} characters at most, on one line."
            )));
        }
        Ok(Some(query.to_string()))
    }
}
