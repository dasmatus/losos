//! The lines of one file's diff, hunk by hunk.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// What one line of a diff is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Context,
    Added,
    Removed,
}

/// One line of a hunk. `number` is its place in the head's file, for context
/// and added lines.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(text), copy(kind, number), new, build)]
pub(crate) struct Line {
    kind: Kind,
    number: Option<u32>,
    text: String,
}

/// The lines of one file's diff, hunk by hunk.
#[derive(Debug, Clone, PartialEq, Eq, Default, losos_fields::Fields)]
#[fields(get)]
pub(crate) struct Hunk {
    lines: Vec<Line>,
}

impl Hunk {
    pub(crate) fn added(&self) -> usize {
        self.lines.iter().filter(|l| l.kind == Kind::Added).count()
    }

    /// Read `git diff`'s text for one file (everything from the first `@@`
    /// on; the header lines before it are skipped) into its hunks.
    pub(crate) fn parse(patch: &str) -> Vec<Hunk> {
        let mut hunks: Vec<Hunk> = Vec::new();
        let mut next_new = 0u32;
        for raw in patch.lines() {
            if let Some(start) = Self::start(raw) {
                hunks.push(Self::default());
                next_new = start;
                continue;
            }
            let Some(hunk) = hunks.last_mut() else {
                continue;
            };
            let (kind, text) = match raw.as_bytes().first() {
                Some(b'+') => (Kind::Added, &raw[1..]),
                Some(b'-') => (Kind::Removed, &raw[1..]),
                Some(b' ') => (Kind::Context, &raw[1..]),
                // An empty context line, as some tools write it.
                None => (Kind::Context, ""),
                // "\ No newline at end of file", and anything else.
                _ => continue,
            };
            let new = if kind == Kind::Removed {
                None
            } else {
                let number = next_new;
                next_new += 1;
                Some(number)
            };
            hunk.lines.push(Line {
                kind,
                number: new,
                text: text.to_string(),
            });
        }
        hunks.retain(|h| h.added() > 0);
        hunks
    }

    /// The new side's first line from `@@ -a,b +c,d @@`.
    fn start(line: &str) -> Option<u32> {
        let rest = line.strip_prefix("@@ -")?;
        let plus = rest.find(" +")?;
        let after = &rest[plus + 2..];
        let end = after.find([',', ' '])?;
        after[..end].parse().ok()
    }
}
