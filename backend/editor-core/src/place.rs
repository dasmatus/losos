//! Places in a text: bytes for Rust, UTF-16 units for browsers and
//! editors, and lines.

use core::ops::Range;

#[derive(Debug, Clone, Copy)]
pub struct Place<'a> {
    text: &'a str,
}

impl<'a> Place<'a> {
    #[must_use]
    pub fn new(text: &'a str) -> Place<'a> {
        Place { text }
    }

    /// The byte a place in UTF-16 units stands at, never inside a letter.
    #[must_use]
    pub fn byte(self, units: usize) -> usize {
        let mut passed = 0;
        for (byte, letter) in self.text.char_indices() {
            if passed >= units {
                return byte;
            }
            passed += letter.len_utf16();
        }
        self.text.len()
    }

    /// The place of a byte.
    #[must_use]
    pub fn units(self, byte: usize) -> usize {
        let before = self.text.get(..byte).unwrap_or(self.text);
        before.encode_utf16().count()
    }

    /// Where a line starts, as a byte. A line past the end is the end.
    fn start(self, line: usize) -> usize {
        if line == 0 {
            return 0;
        }
        self.text
            .match_indices('\n')
            .nth(line - 1)
            .map_or(self.text.len(), |(byte, _)| byte + 1)
    }

    /// A stretch of bytes, in units.
    #[must_use]
    pub fn range(self, from: usize, to: usize) -> Range<usize> {
        self.units(from)..self.units(to)
    }

    /// The offset of a line and a place on it, both from 0.
    #[must_use]
    pub fn offset(self, line: usize, units: usize) -> usize {
        let start = self.start(line);
        let rest = self.text.get(start..).unwrap_or_default();
        let length = rest.split('\n').next().unwrap_or_default();
        self.units(start) + units.min(length.encode_utf16().count())
    }

    /// The line an offset is on and the place on it, both from 0.
    #[must_use]
    pub fn line(self, units: usize) -> (usize, usize) {
        let byte = self.byte(units);
        let before = self.text.get(..byte).unwrap_or_default();
        let start = before.rfind('\n').map_or(0, |end| end + 1);
        let on_line = before.get(start..).unwrap_or_default();
        (before.matches('\n').count(), on_line.encode_utf16().count())
    }

    /// The byte of a flaw: its line and column, both in letters from 1.
    #[must_use]
    pub fn letter(self, line: usize, column: usize) -> usize {
        let start = self.start(line.saturating_sub(1));
        let rest = self.text.get(start..).unwrap_or_default();
        let on_line = rest.split('\n').next().unwrap_or_default();
        let reached = on_line.char_indices().nth(column.saturating_sub(1));
        start + reached.map_or(on_line.len(), |(byte, _)| byte)
    }
}
