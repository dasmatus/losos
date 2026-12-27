//! Switching one option in a file without touching the rest of it.

use super::Overrides;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// What a [`Patch`] sets an option to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Value<'a> {
    Switch(bool),
    /// A string that needs no escaping, or `null`.
    Text(Option<&'a str>),
}

/// One option to set, `losos.<key> = <value>;`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Patch<'a> {
    key: &'a str,
    value: Value<'a>,
}

impl<'a> Patch<'a> {
    /// `losos.<key>` set to `on`.
    #[must_use]
    pub fn new(key: &'a str, on: bool) -> Self {
        Patch {
            key,
            value: Value::Switch(on),
        }
    }

    /// `losos.<key>` set to a string, or to `null`. The caller has checked
    /// that `text` holds nothing Nix would read as more than a string.
    pub(crate) fn text(key: &'a str, text: Option<&'a str>) -> Self {
        Patch {
            key,
            value: Value::Text(text),
        }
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
        let new = match self.value {
            Value::Switch(on) => format!("  losos.{} = {on};", self.key),
            Value::Text(Some(text)) => format!("  losos.{} = \"{text}\";", self.key),
            Value::Text(None) => format!("  losos.{} = null;", self.key),
        };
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
