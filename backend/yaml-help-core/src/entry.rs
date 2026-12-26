//! One key or value of a file, and where it stands.

use alloc::{string::String, vec::Vec};
use core::ops::Range;

/// A step from a mapping or a list into it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Step {
    Key(String),
    Item(usize),
}

/// A place in the file: every key and item above it.
pub(crate) type Path = Vec<Step>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Role {
    /// A name with a `:` after it. Its path ends with itself.
    Key,
    /// A value on the line of its key.
    Value,
    /// A value that begins its line or list item, where a key could stand.
    Alone,
    /// One in `{ }` where a key could stand.
    Inline,
    /// The lines under `|` or `>`.
    Block,
}

#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(path, range, text), copy(role, column), build)]
pub(crate) struct Entry {
    path: Path,
    role: Role,
    /// Its bytes, without quotes.
    range: Range<usize>,
    text: String,
    /// How far into its line it begins, in letters.
    column: usize,
}

impl Entry {
    pub(crate) fn is_key(&self) -> bool {
        self.role == Role::Key
    }

    /// The place it stands in: a key's mapping, or a value's own place.
    pub(crate) fn place(&self) -> &[Step] {
        match self.role {
            Role::Key => self.path.split_last().map_or(&[], |(_, place)| place),
            _ => &self.path,
        }
    }

    /// More of a value that goes on over several lines.
    pub(crate) fn go_on(&mut self, more: &str, end: usize) {
        self.text.push(' ');
        self.text.push_str(more);
        self.range.end = end;
    }

    pub(crate) fn holds(&self, at: usize) -> bool {
        self.range.start <= at && at <= self.range.end
    }
}
