//! What a copy's console says about its sign-in.

use crate::{Clean, Code};

/// Where the guest's `t3 connect` stands, by the last thing it said.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Console {
    /// Nothing yet: it boots, or installs T3 Code.
    Quiet,
    /// A code waits for a person.
    Waiting(Code),
    /// The guest's unit said it is connected.
    Connected,
}

impl Console {
    /// Read the guest's serial console.
    #[must_use]
    pub fn read(stdout: &[u8]) -> Self {
        let shown = Clean::read(stdout);
        let last = shown.lines().rev().find_map(Self::line);
        last.unwrap_or(Self::Quiet)
    }

    fn line(line: &str) -> Option<Self> {
        if Self::said(line, "losos-t3code: connected") == Some("") {
            return Some(Self::Connected);
        }
        Self::said(line, "Code: ")
            .and_then(Code::parse)
            .map(Self::Waiting)
    }

    /// What follows `words` at the start of a message. The console may put
    /// the time and the unit before one: `[   42.1] npx[812]: `.
    fn said<'a>(line: &'a str, words: &str) -> Option<&'a str> {
        let (before, after) = line.rsplit_once(words)?;
        let before = before.trim_end();
        (before.is_empty() || before.ends_with([':', ']'])).then_some(after)
    }
}

#[cfg(test)]
#[path = "console_tests.rs"]
mod tests;
