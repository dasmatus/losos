//! Where the install is, for a failure and the watcher.

use alloc::borrow::ToOwned;
use alloc::string::String;

/// The step the install is on.
#[derive(Debug, Clone, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, take(title), build)]
pub struct Place {
    /// The step's title; empty before the first step.
    title: String,
    /// Which step it is, from 1.
    number: usize,
    total: usize,
}

impl Place {
    /// Before the first step.
    #[must_use]
    pub const fn before_the_first_step() -> Self {
        Self {
            title: String::new(),
            number: 0,
            total: 0,
        }
    }

    /// The step's name in a failure report.
    #[must_use]
    pub fn name(&self) -> String {
        if self.title.is_empty() {
            "Preparing the installer".to_owned()
        } else {
            self.title.clone()
        }
    }
}

#[cfg(test)]
mod tests;
