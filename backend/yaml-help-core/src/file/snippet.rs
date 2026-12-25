//! What choosing a key writes: its `:`, and the lines under it.

use alloc::{
    format,
    string::{String, ToString},
};

use crate::{schema::Schema, types::Type};

/// Where a key is being written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Spot {
    /// Its `:` is there already.
    Named,
    /// Between `{` and `}`.
    Inline,
    /// On a line, this many letters past the line's own indentation.
    Line(usize),
}

impl Spot {
    /// What a key writes here, going by what it takes first.
    pub(super) fn writes(self, schema: &Schema, name: &str, says: &str) -> String {
        let past = match self {
            Spot::Named => return name.to_string(),
            Spot::Inline => return format!("{name}: ${{1}}"),
            Spot::Line(past) => " ".repeat(past),
        };
        match Type::read(says).first() {
            Some(Type::List(_)) => format!("{name}:\n{past}  - ${{1}}"),
            Some(Type::Own(_) | Type::With) => format!("{name}:\n{past}  ${{1}}"),
            Some(Type::Named(mapping)) if schema.members(mapping).is_some() => {
                format!("{name}:\n{past}  ${{1}}")
            }
            _ => format!("{name}: ${{1}}"),
        }
    }
}
