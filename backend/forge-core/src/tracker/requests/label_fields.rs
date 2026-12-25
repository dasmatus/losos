//! A new label or a change to one.

use super::look::Look;
use crate::access::Refusal;
use alloc::string::String;
use serde::Deserialize;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct LabelFields {
    name: Option<String>,
    color: Option<String>,
    description: Option<String>,
}

impl LabelFields {
    #[must_use]
    pub fn color(&self) -> Option<&str> {
        self.color.as_deref()
    }

    #[must_use]
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// The name of a new label, trimmed.
    ///
    /// # Errors
    /// What is wrong with its name or its colour.
    pub fn new_name(&self) -> Result<String, Refusal> {
        let name = Look::name(self.name.as_deref(), "label")?
            .ok_or_else(|| Refusal::bad("A label needs a name."))?;
        Look::check_color(self.color.as_deref())?;
        Ok(name)
    }

    /// The new name of a label there is, if it changes.
    ///
    /// # Errors
    /// What is wrong with its colour or its name.
    pub fn changed_name(&self) -> Result<Option<String>, Refusal> {
        Look::check_color(self.color.as_deref())?;
        Look::name(self.name.as_deref(), "label")
    }

    /// Whether a new label says more than its name.
    #[must_use]
    pub fn says_more(&self) -> bool {
        self.color.is_some() || self.description.is_some()
    }
}

#[cfg(test)]
mod tests;
