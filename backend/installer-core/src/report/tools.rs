//! What other programs printed, as a report's lines.

use crate::output::Terminal;
use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;

/// A program's output, as the bytes it wrote.
pub struct ToolOutput;

impl ToolOutput {
    /// The last 300 lines of the kept install log, which is as many as a
    /// report carries.
    #[must_use]
    pub fn tail(raw: &[u8]) -> Vec<String> {
        let mut lines = Terminal::lines(&String::from_utf8_lossy(raw));
        let start = lines.len().saturating_sub(300);
        lines.split_off(start)
    }

    /// The journal's lines, as they are.
    #[must_use]
    pub fn journal(raw: &[u8]) -> Vec<String> {
        String::from_utf8_lossy(raw)
            .lines()
            .map(str::to_owned)
            .collect()
    }
}

#[cfg(test)]
mod tests;
