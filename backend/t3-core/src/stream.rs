//! The streams of a session.

/// Where bytes of a session come from or go to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stream {
    /// The agent's standard input.
    Input,
    /// Its standard output.
    Output,
    /// Its standard error.
    Errors,
    /// A carried connection, by its number.
    Port(u32),
}

impl Stream {
    /// Its number in a frame: the first three are the agent's own.
    #[must_use]
    pub fn number(self) -> u32 {
        match self {
            Self::Input => 0,
            Self::Output => 1,
            Self::Errors => 2,
            Self::Port(number) => number,
        }
    }

    pub(crate) fn of(number: u32) -> Self {
        match number {
            0 => Self::Input,
            1 => Self::Output,
            2 => Self::Errors,
            _ => Self::Port(number),
        }
    }
}
