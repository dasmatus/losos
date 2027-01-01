//! The labels a pull request is to have, by name.

use super::Refusal;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde::Deserialize;

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, losos_fields::Fields)]
#[fields(new)]
pub struct LabelNames {
    labels: Vec<String>,
}

impl LabelNames {
    /// The names, trimmed and once each whatever their letter case.
    ///
    /// # Errors
    /// That one is empty or too long.
    pub fn check(&self) -> Result<Vec<String>, Refusal> {
        let mut names: Vec<String> = Vec::new();
        for name in &self.labels {
            let name = name.trim();
            if name.is_empty() || name.chars().count() > 50 {
                return Err(Refusal::bad("A label name is 1 to 50 characters."));
            }
            if !names.iter().any(|had| had.eq_ignore_ascii_case(name)) {
                names.push(name.to_string());
            }
        }
        Ok(names)
    }
}
