//! One change to many issues.

use super::IssueFields;
use crate::access::Refusal;
use alloc::string::String;
use alloc::vec::Vec;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct BulkChange {
    keys: Vec<String>,
    change: IssueFields,
}

impl BulkChange {
    #[must_use]
    pub fn keys(&self) -> &[String] {
        &self.keys
    }

    #[must_use]
    pub fn change(&self) -> &IssueFields {
        &self.change
    }

    /// # Errors
    /// When it is over 500 issues.
    pub fn check(&self) -> Result<(), Refusal> {
        if self.keys.len() > 500 {
            return Err(Refusal::bad("At most 500 issues at a time."));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
