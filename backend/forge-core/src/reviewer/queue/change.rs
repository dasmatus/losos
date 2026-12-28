//! What happened to a pull request, as far as the reviewer cares.

use super::Reason;

/// A pull request event read for the review queue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    /// Closed or merged: nothing for it waits any more.
    Over,
    /// Something to review, and how much of it.
    Review(Reason),
    /// Nothing to do with the code.
    Other,
}

impl Change {
    /// The change an event's action names.
    #[must_use]
    pub fn of(action: &str) -> Change {
        match action {
            "closed" | "merged" => Change::Over,
            "opened" | "reopened" => Change::Review(Reason::Opened),
            "synchronize" => Change::Review(Reason::Pushed),
            _ => Change::Other,
        }
    }
}
