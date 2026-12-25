//! Terminal output as plain lines.

use alloc::string::String;
use alloc::vec::Vec;

/// Text a terminal would show, without what steers the terminal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clean(String);

impl Clean {
    /// Drop the escape codes and the control characters. Broken UTF-8
    /// becomes the replacement character. An escape code that is not finished
    /// on its line ends with it, so it hides nothing after.
    #[must_use]
    pub fn read(bytes: &[u8]) -> Self {
        let mut kept = Vec::with_capacity(bytes.len());
        let mut left = bytes;
        while let Some((&byte, rest)) = left.split_first() {
            left = if byte == 0x1b {
                Self::after_escape(rest)
            } else {
                kept.push(byte);
                rest
            };
        }
        let shown = String::from_utf8_lossy(&kept);
        let plain = |c: &char| matches!(c, '\n' | '\r') || !c.is_control();
        Self(shown.chars().filter(plain).collect())
    }

    /// What follows an escape code whose first byte is already gone.
    fn after_escape(code: &[u8]) -> &[u8] {
        match code.split_first() {
            // Colours and the cursor: parameters, then one letter.
            Some((b'[', rest)) => Self::after_last(rest, |byte| matches!(byte, 0x20..=0x3f)),
            // A title or a link: text up to a bell or `ESC \`.
            Some((b']' | b'P' | b'X' | b'^' | b'_', rest)) => {
                let ends = |byte: &u8| matches!(byte, 0x07 | 0x1b | b'\n' | b'\r');
                let end = rest.iter().position(ends).unwrap_or(rest.len());
                let after = &rest[end..];
                let closed = after.strip_prefix(b"\x07");
                closed.or(after.strip_prefix(b"\x1b\\")).unwrap_or(after)
            }
            Some(_) => Self::after_last(code, |byte| matches!(byte, 0x20..=0x2f)),
            None => code,
        }
    }

    /// Past the bytes `inside` a code and the letter that ends it.
    fn after_last(code: &[u8], inside: impl Fn(u8) -> bool) -> &[u8] {
        let end = code.iter().position(|&byte| !inside(byte));
        let left = &code[end.unwrap_or(code.len())..];
        match left.split_first() {
            Some((0x30..=0x7e, after)) => after,
            _ => left,
        }
    }

    /// The lines with something on them, trimmed. A carriage return starts
    /// a line of its own, as a progress bar's do.
    pub fn lines(&self) -> impl DoubleEndedIterator<Item = &str> {
        let ends = |c: char| matches!(c, '\n' | '\r');
        self.0.split(ends).map(str::trim).filter(|l| !l.is_empty())
    }

    /// The last line, cut to 200 characters: why a container ended.
    #[must_use]
    pub fn last_words(&self) -> Option<String> {
        let last = self.lines().next_back()?;
        Some(last.chars().take(200).collect())
    }
}

#[cfg(test)]
#[path = "clean_tests.rs"]
mod tests;
