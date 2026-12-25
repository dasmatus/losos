//! Switching one option in a file without touching the rest of it.

use super::Overrides;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// One boolean option to set, `losos.<key> = <on>;`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Patch<'a> {
    key: &'a str,
    on: bool,
}

impl<'a> Patch<'a> {
    /// `losos.<key>` set to `on`.
    #[must_use]
    pub fn new(key: &'a str, on: bool) -> Self {
        Patch { key, on }
    }

    /// `losos.sharingMyStorage`, the switch `change --mode` turns.
    #[must_use]
    pub fn sharing_my_storage(on: bool) -> Self {
        Patch::new("sharingMyStorage", on)
    }

    /// `lines` with the option set: its first assignment replaced in place,
    /// else a new line before the closing brace, else one at the end. The
    /// key is matched as a whole name, and never inside a comment.
    #[must_use]
    pub fn into_lines(self, lines: &[String]) -> Vec<String> {
        let new = format!("  losos.{} = {};", self.key, self.on);
        let mut out = lines.to_vec();
        let assigned = lines
            .iter()
            .position(|line| Overrides(line).lookup(self.key).is_some());
        match assigned {
            Some(at) => out[at] = new,
            None if out.last().is_some_and(|last| last.contains('}')) => {
                out.insert(out.len() - 1, new);
            }
            None => out.push(new),
        }
        out
    }
}
