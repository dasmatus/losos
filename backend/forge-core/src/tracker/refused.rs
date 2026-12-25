//! Why the tracker's store refuses a change.

use alloc::string::String;

/// A change that asks for something the tracker does not allow.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Refused {
    #[error("a priority is 0 to 4")]
    Priority,
    #[error("a due date is YYYY-MM-DD")]
    Due,
    #[error("that state is another project's")]
    State,
    #[error("that cycle is another project's")]
    Cycle,
    #[error("that label is another project's")]
    Label,
    #[error("an issue cannot be under itself")]
    UnderItself,
    #[error("{0} is not a relation")]
    Relation(String),
}

impl Refused {
    /// Whether `text`, why the store refused a change, is about what was
    /// asked for, so the person reads it.
    #[must_use]
    pub fn is_asked(text: &str) -> bool {
        ["cannot be under itself", "another project", "YYYY"]
            .iter()
            .any(|words| text.contains(words))
    }
}

#[cfg(test)]
mod tests;
