//! The lines a line comment may sit on.

use crate::git::FileDiff;
use crate::records::Side;

/// The files of a pull request's diff.
#[derive(Debug, Clone, Copy)]
pub struct ShownLines<'a>(pub &'a [FileDiff]);

impl ShownLines<'_> {
    /// Whether the diff shows this line of `file_path` on this side.
    #[must_use]
    pub fn hold(&self, file_path: &str, side: Side, line: i64) -> bool {
        self.0
            .iter()
            .find(|file| file.path == file_path)
            .and_then(|file| file.patch.as_deref())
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
mod tests {
    use super::ShownLines;
    use crate::git::FileDiff;
    use crate::records::Side;

    #[test]
    fn only_lines_the_diff_shows_take_comments() {
        let files = [FileDiff {
            path: "a.txt".into(),
            old_path: None,
            status: "modified",
            additions: 0,
            deletions: 0,
            binary: false,
            patch: Some("@@ -3,3 +3,4 @@ fn\n one\n-two\n+zwei\n+drei\n three\n".into()),
            too_large: false,
        }];
        let shown = ShownLines(&files);
        // Context: old 3 / new 3.
        assert!(shown.hold("a.txt", Side::New, 3));
        assert!(shown.hold("a.txt", Side::Old, 3));
        // The removed line is old 4, the two added are new 4 and 5.
        assert!(shown.hold("a.txt", Side::Old, 4));
        assert!(shown.hold("a.txt", Side::New, 4));
        assert!(shown.hold("a.txt", Side::New, 5));
        // Trailing context: old 5 / new 6.
        assert!(shown.hold("a.txt", Side::New, 6));
        assert!(!shown.hold("a.txt", Side::New, 7));
        assert!(!shown.hold("a.txt", Side::Old, 1));
        assert!(!shown.hold("b.txt", Side::New, 3));
    }
}
