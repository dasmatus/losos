//! Following the installer's kept log: where to read on, and what the bytes
//! read since last time say.

use super::Measure;
use crate::output::Terminal;
use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;

/// What a stretch of the log told: the last progress in it, and its lines.
#[derive(Debug, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(lines), copy(measure))]
pub struct LogNews {
    measure: Option<Measure>,
    lines: Vec<String>,
}

/// How far a log was read, and the line it was in the middle of.
#[derive(Debug, Default)]
pub struct LogFollow {
    offset: u64,
    pending: Vec<u8>,
}

impl LogFollow {
    /// Where to read on in a log that is `len` bytes long; none when it has
    /// nothing new. A log that shrank is read again from its start.
    pub fn read_from(&mut self, len: u64) -> Option<u64> {
        if len < self.offset {
            self.offset = 0;
            self.pending.clear();
        }
        (len != self.offset).then_some(self.offset)
    }

    /// Take the bytes read from there on. A line without its end waits for
    /// the rest, but its progress is told at once.
    pub fn take(&mut self, read: &[u8]) -> LogNews {
        let count = u64::try_from(read.len()).unwrap_or(0);
        self.offset = self.offset.saturating_add(count);
        self.pending.extend_from_slice(read);
        let measure = Measure::last_in(&String::from_utf8_lossy(&self.pending));
        let mut lines = Vec::new();
        while let Some(end) = self.pending.iter().position(|&byte| byte == b'\n') {
            let line: Vec<u8> = self.pending.drain(..=end).collect();
            let text = String::from_utf8_lossy(&line[..end]);
            lines.push(Terminal::last_drawn(&text).to_owned());
        }
        self.drop_old_draws();
        LogNews { measure, lines }
    }

    /// What a progress line drew before its latest redraw is of no more use.
    fn drop_old_draws(&mut self) {
        let redraw = self.pending.iter().rposition(|&byte| byte == b'\r');
        if let Some(at) = redraw.filter(|at| at + 1 < self.pending.len()) {
            self.pending.drain(..at);
        }
    }
}

#[cfg(test)]
mod tests;
