//! One row of the panel, and the Plymouth messages that carry the rows.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// One row of the panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Row {
    /// The panel's headline, in the accent colour.
    Head(String),
    /// Something to read off the screen: bold.
    Strong(String),
    /// A warning headline, in yellow.
    Warn(String),
    /// Secondary text.
    Muted(String),
    /// Plain text.
    Plain(String),
    /// The step running now, which the theme pulses.
    Current(String),
    /// An empty row.
    Gap,
}

impl Row {
    fn encode(&self) -> String {
        let (style, text) = match self {
            Row::Head(text) => ('#', text),
            Row::Strong(text) => ('@', text),
            Row::Warn(text) => ('!', text),
            Row::Muted(text) => ('~', text),
            Row::Plain(text) => (' ', text),
            Row::Current(text) => ('>', text),
            Row::Gap => return String::new(),
        };
        // `|` separates rows, so none may appear inside one.
        format!("{style}{}", text.replace('|', "/"))
    }

    /// The longest part of a status one Plymouth message carries. The
    /// protocol takes at most 254 bytes after its own framing; this leaves
    /// room for the `losos+:` prefix.
    fn part_bytes() -> usize {
        200
    }

    /// The rows as the Plymouth messages that carry them: `losos+:` for each
    /// part but the last, `losos:` for the last, which the theme draws.
    #[must_use]
    pub fn messages(rows: &[Row]) -> Vec<String> {
        let text = rows.iter().map(Row::encode).collect::<Vec<_>>().join("|");
        let mut parts = Vec::new();
        let mut rest = text.as_str();
        while rest.len() > Self::part_bytes() {
            let mut cut = Self::part_bytes();
            while !rest.is_char_boundary(cut) {
                cut -= 1;
            }
            parts.push(format!("losos+:{}", &rest[..cut]));
            rest = &rest[cut..];
        }
        parts.push(format!("losos:{rest}"));
        parts
    }
}

#[cfg(test)]
mod tests;
