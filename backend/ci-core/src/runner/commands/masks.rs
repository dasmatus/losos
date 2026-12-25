//! The secrets a job asked to keep out of its log.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// Every value masked so far.
#[derive(Debug, Clone, Default)]
pub struct Masks(Vec<String>);

impl Masks {
    /// Mask `secret` from here on. An empty one would match everywhere.
    pub fn add(&mut self, secret: &str) {
        if !secret.is_empty() {
            self.0.push(secret.to_string());
        }
    }

    /// Replace every masked value in `line` by `***`.
    #[must_use]
    pub fn hide(&self, line: &str) -> String {
        self.0.iter().fold(line.to_string(), |shown, secret| {
            shown.replace(secret.as_str(), "***")
        })
    }
}
