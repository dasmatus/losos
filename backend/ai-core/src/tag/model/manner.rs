//! How freely the model answers one ask.

/// The manner of an answer.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Manner {
    /// A short think, and words of its own.
    #[default]
    Free,
    /// Keeps to the steps it was given.
    Steady,
    /// Steady, and with no thinking first: a greeting.
    Brief,
}

impl Manner {
    #[must_use]
    pub fn of(small_talk: bool, has_steps: bool) -> Self {
        match (small_talk, has_steps) {
            (true, _) => Self::Brief,
            (false, true) => Self::Steady,
            (false, false) => Self::Free,
        }
    }
}
