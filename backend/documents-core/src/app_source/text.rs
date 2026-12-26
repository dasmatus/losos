//! The source as text: its lines.

use alloc::{
    format,
    string::{String, ToString},
};

/// An app's source.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(names(value), new)]
pub struct SourceText<'a>(&'a str);

impl SourceText<'_> {
    /// The line, from 1, that a byte offset is on.
    #[must_use]
    pub fn line_of(&self, offset: u32) -> usize {
        let end = (offset as usize).min(self.0.len());
        self.0[..end].matches('\n').count() + 1
    }

    /// The text of a line, trimmed and cut short, for a sentence about it.
    #[must_use]
    pub fn line_text(&self, line: usize) -> String {
        let text = self.0.lines().nth(line - 1).unwrap_or("").trim();
        if text.chars().count() > 80 {
            let cut: String = text.chars().take(77).collect();
            format!("{cut}...")
        } else {
            text.to_string()
        }
    }
}
