//! What the machine's console says of its worker.

use crate::Clean;

/// The guest's serial console.
#[derive(Debug, Clone, Copy)]
pub struct Console<'a>(&'a [u8]);

impl<'a> Console<'a> {
    #[must_use]
    pub fn new(shown: &'a [u8]) -> Self {
        Self(shown)
    }

    /// Whether the worker said that it takes agents
    /// (`modules/t3code/worker.nix`).
    #[must_use]
    pub fn takes_agents(self) -> bool {
        Clean::read(self.0).lines().any(Self::listens)
    }

    /// `listening on` at the start of a message. The console may put the
    /// time and the unit before one: `[   42.1] losos-t3code[812]: `.
    fn listens(line: &str) -> bool {
        line.split_once("listening on ").is_some_and(|(before, _)| {
            let before = before.trim_end();
            before.is_empty() || before.ends_with([':', ']'])
        })
    }
}

#[cfg(test)]
#[path = "console_tests.rs"]
mod tests;
