//! The name a person shows, set from their own account.

use alloc::string::{String, ToString};

use crate::document::Document;
use crate::refused::{BadDetails, Refused};

/// A name a person may show: one line of 1 to 100 characters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisplayName(String);

impl DisplayName {
    /// Check a name, without the space around it.
    ///
    /// # Errors
    /// With what is wrong with it.
    pub fn checked(name: &str) -> Result<DisplayName, BadDetails> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 100 {
            return Err(BadDetails::new("a name is 1 to 100 characters".into()));
        }
        if name.chars().any(char::is_control) {
            return Err(BadDetails::new("a name is one line of text".into()));
        }
        Ok(DisplayName(name.to_string()))
    }

    /// The name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Document {
    /// Show `name` as `shown`.
    ///
    /// # Errors
    /// When nobody has that name.
    pub fn set_display_name(&mut self, name: &str, shown: DisplayName) -> Result<(), Refused> {
        self.known(name)?.set_displayname(shown.0);
        Ok(())
    }
}
