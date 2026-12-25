//! A runner asking for work, and naming the job it reports on.

use alloc::string::ToString;

use serde::Deserialize;

/// The body of a claim: how long the runner waits for work.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct ClaimWait {
    #[serde(default)]
    wait: u32,
}

impl ClaimWait {
    /// In seconds; nobody is kept longer than half a minute.
    #[must_use]
    pub fn seconds(self) -> u32 {
        self.wait.min(30)
    }
}

/// A job of this box, as a computer names it.
pub struct JobId;

impl JobId {
    /// The id in `text`, written the one way ids are written.
    #[must_use]
    pub fn read(text: &str) -> Option<i64> {
        let id = text.parse::<i64>().ok()?;
        (id > 0 && id.to_string() == text).then_some(id)
    }
}

#[cfg(test)]
mod tests;
