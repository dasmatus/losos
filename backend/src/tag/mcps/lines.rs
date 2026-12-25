//! The JSON lines a stdio MCP server writes, each and all of them bounded
//! before they are held: a server may write forever and never end a line.

use super::McpLimit;
use serde_json::Value;
use std::io::{BufRead, Read};

/// The values on `reader`, one a line, until it ends or a bound is passed.
/// A line that is not JSON is skipped.
pub(super) struct JsonLines<R> {
    reader: R,
    left: usize,
}

impl<R: BufRead> JsonLines<R> {
    pub(super) fn of(reader: R) -> Self {
        JsonLines {
            reader,
            left: McpLimit::ResponseBytes.count(),
        }
    }

    /// The next line's bytes, or `None` at the end or past a bound.
    fn line(&mut self) -> Option<Vec<u8>> {
        let most = self.left.min(McpLimit::LineBytes.count());
        let room = u64::try_from(most).ok()?.saturating_add(1);
        let mut line = Vec::new();
        let read = self
            .reader
            .by_ref()
            .take(room)
            .read_until(b'\n', &mut line)
            .ok()?;
        if read == 0 || read > most {
            return None;
        }
        self.left -= read;
        Some(line)
    }
}

impl<R: BufRead> Iterator for JsonLines<R> {
    type Item = Value;

    fn next(&mut self) -> Option<Value> {
        loop {
            if let Ok(value) = serde_json::from_slice(&self.line()?) {
                return Some(value);
            }
        }
    }
}

#[cfg(test)]
mod tests;
