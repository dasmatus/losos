//! One line of an `overrides.nix`, and the assignments on it.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// One line of the file, or one statement of a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(names(value), new)]
pub struct Line<'a>(&'a str);

impl<'a> Line<'a> {
    /// `losos.<key> = <value>;` as `(key, value)`, or `None` when the line
    /// assigns no `losos.*` option. The left side must be an option, not
    /// merely contain one, so a longer name or a mention in a comment never
    /// matches. A one-line body's braces are cut off both ends.
    #[must_use]
    pub fn assignment(self) -> Option<(String, String)> {
        if self.0.trim_start().starts_with('#') {
            return None;
        }
        let (lhs, rhs) = self.0.split_once('=')?;
        // Whatever opens the statement (`{`, or a whole `{ ... }: {` header
        // on a one-line body) ends at its last brace.
        let key = lhs
            .rsplit('{')
            .next()
            .unwrap_or(lhs)
            .trim()
            .strip_prefix("losos.")?;
        if key.is_empty() || !key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.') {
            return None;
        }
        // The terminator, a closing brace from a one-line body, then the
        // terminator again in case the brace hid it.
        let value = Line(rhs).without_comment();
        let value = value.trim().trim_end_matches(';').trim();
        let value = value.trim_end_matches('}').trim();
        let value = value.trim_end_matches(';').trim();
        Some((key.to_string(), value.to_string()))
    }

    /// The line up to its first `#` outside a double-quoted string: inside
    /// one it is part of the value, as in `"git+file:///etc/nixos#install"`.
    pub(super) fn without_comment(self) -> &'a str {
        self.cuts('#').next().map_or(self.0, |at| &self.0[..at])
    }

    /// The text before a comment, cut at every `;` outside a string, so a
    /// second assignment on a line is read like one on a line of its own.
    #[must_use]
    pub fn statements(self) -> Vec<&'a str> {
        Line(self.without_comment()).split_statements()
    }

    /// The text cut at every `;` outside a string, comments not looked for.
    pub(super) fn split_statements(self) -> Vec<&'a str> {
        let mut out = Vec::new();
        let mut start = 0;
        for at in self.cuts(';') {
            out.push(&self.0[start..at]);
            start = at + 1;
        }
        out.push(&self.0[start..]);
        out
    }

    /// Where `mark` stands outside a double-quoted string.
    fn cuts(self, mark: char) -> impl Iterator<Item = usize> + 'a {
        let mut in_string = false;
        let mut escaped = false;
        self.0.char_indices().filter_map(move |(at, c)| {
            match c {
                _ if escaped => escaped = false,
                '\\' if in_string => escaped = true,
                '"' => in_string = !in_string,
                _ if c == mark && !in_string => return Some(at),
                _ => {}
            }
            None
        })
    }
}
