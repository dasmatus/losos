//! A file's hunks cut to what one question holds, as the model reads them.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use super::{Hunk, Kind, Line};

/// One request's worth of a file: whole hunks while they fit, a long hunk
/// cut at a line.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub(crate) struct Piece {
    lines: Vec<Line>,
}

impl Piece {
    /// The added line numbered `n`, if this piece shows one.
    pub(crate) fn added_line(&self, number: u32) -> Option<&Line> {
        self.lines
            .iter()
            .find(|l| l.kind() == Kind::Added && l.number() == Some(number))
    }

    pub(crate) fn added(&self) -> usize {
        self.lines
            .iter()
            .filter(|l| l.kind() == Kind::Added)
            .count()
    }

    /// The lines as the model reads them: the new line number, `+`, `-` or
    /// a space, and the code. Hunks are apart by an empty line.
    pub(crate) fn render(&self) -> String {
        let mut out = String::new();
        let mut last: Option<u32> = None;
        for line in &self.lines {
            if let (Some(prev), Some(n)) = (last, line.number()) {
                if n > prev + 1 {
                    out.push('\n');
                }
            }
            let mark = match line.kind() {
                Kind::Added => '+',
                Kind::Removed => '-',
                Kind::Context => ' ',
            };
            let shown = match line.number() {
                Some(n) => format!("{n:>5} {mark} {}", line.text()),
                None => format!("      {mark} {}", line.text()),
            };
            out.push_str(shown.trim_end());
            out.push('\n');
            if line.number().is_some() {
                last = line.number();
            }
        }
        out.trim_end().to_string()
    }

    /// Cut a file's hunks into pieces of at most `max_lines` shown lines. Hunks
    /// stay whole when they fit; a hunk longer than that is cut, each part
    /// keeping at most three lines before it as context.
    pub(crate) fn cut(hunks: &[Hunk], max_lines: usize) -> Vec<Piece> {
        let max_lines = max_lines.max(8);
        let mut out: Vec<Piece> = Vec::new();
        let mut current: Vec<Line> = Vec::new();
        for hunk in hunks {
            if !current.is_empty() && current.len() + hunk.lines().len() > max_lines {
                out.push(Piece {
                    lines: core::mem::take(&mut current),
                });
            }
            if hunk.lines().len() <= max_lines {
                current.extend(hunk.lines().iter().cloned());
                continue;
            }
            let mut start = 0;
            while start < hunk.lines().len() {
                let lead = start.min(3);
                let end = (start + max_lines - lead).min(hunk.lines().len());
                let part = Piece {
                    lines: hunk.lines()[start - lead..end].to_vec(),
                };
                if part.added() > 0 {
                    out.push(part);
                }
                start = end;
            }
        }
        if !current.is_empty() {
            out.push(Piece { lines: current });
        }
        out.retain(|p| p.added() > 0);
        out
    }
}
