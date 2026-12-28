//! What can be wrong in a command, by the sentence it is told with.

use alloc::{format, string::String};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Slip {
    /// A quote that is not closed.
    Quote,
    /// `if`, `for`, a bracket and the like, with nothing that ends them.
    Open,
    /// `fi`, `done` and the like, with nothing before them to end.
    Stray,
    /// `then` or `do` left out.
    Missing,
}

impl Slip {
    pub(crate) fn all() -> [Slip; 4] {
        [Slip::Quote, Slip::Open, Slip::Stray, Slip::Missing]
    }

    pub(crate) fn key(self) -> String {
        let name = match self {
            Slip::Quote => "quote",
            Slip::Open => "open",
            Slip::Stray => "stray",
            Slip::Missing => "missing",
        };
        format!("settingsHelp.sh.flaw.{name}")
    }
}
