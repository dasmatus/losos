//! The lines a line comment may sit on.

use crate::git::FileDiff;
use crate::records::Side;

/// The files of a pull request's diff.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(names(value), new)]
pub struct ShownLines<'a>(&'a [FileDiff]);

impl ShownLines<'_> {
    /// Whether the diff shows this line of `file_path` on this side.
    #[must_use]
    pub fn hold(&self, file_path: &str, side: Side, line: i64) -> bool {
        self.0
            .iter()
            .find(|file| *file.path() == file_path)
            .and_then(|file| file.patch().as_deref())
            .is_some_and(|patch| Self::in_patch(patch, side, line))
    }

    fn in_patch(patch: &str, side: Side, line: i64) -> bool {
        let (mut old, mut new) = (0i64, 0i64);
        for text in patch.lines() {
            if let Some(header) = text.strip_prefix("@@ ") {
                let mut parts = header.split_whitespace();
                old = Self::start(parts.next());
                new = Self::start(parts.next());
                continue;
            }
            let (on_old, on_new) = match text.chars().next() {
                Some('+') => (false, true),
                Some('-') => (true, false),
                Some('\\') => (false, false),
                _ => (true, true),
            };
            if (side == Side::New && on_new && new == line)
                || (side == Side::Old && on_old && old == line)
            {
                return true;
            }
            old += i64::from(on_old);
            new += i64::from(on_new);
        }
        false
    }

    /// `-3,4` or `+3,4` → 3.
    fn start(range: Option<&str>) -> i64 {
        range
            .and_then(|range| range[1..].split(',').next())
            .and_then(|start| start.parse::<i64>().ok())
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod tests;
