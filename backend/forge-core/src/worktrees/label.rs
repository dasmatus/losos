//! Worktree and computer names.

use alloc::string::{String, ToString};

/// A worktree or computer name.
pub struct Label;

impl Label {
    /// The longest name kept, in characters.
    #[must_use]
    pub fn longest() -> usize {
        100
    }

    /// The name as a push or a request gave it.
    #[must_use]
    pub fn clean(value: &str) -> Option<String> {
        let text = value.trim();
        let ok = !text.is_empty()
            && text.chars().count() <= Self::longest()
            && !text.chars().any(char::is_control);
        ok.then(|| text.to_string())
    }
}

#[cfg(test)]
mod tests;
