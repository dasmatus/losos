//! What kind an email, phone, address or link of a card is.

use super::{label_word, Line};
use std::collections::HashMap;

#[cfg(test)]
mod tests;

/// A card's Apple `X-ABLabel`s by their group, found once per card.
pub(super) struct Labels {
    groups: HashMap<String, String>,
}

impl Labels {
    /// Group names match whatever their case; a group's first label counts.
    pub(super) fn of(lines: &[Line]) -> Self {
        let mut groups = HashMap::new();
        for line in lines {
            if line.name == "X-ABLABEL" && !line.group.is_empty() {
                groups
                    .entry(line.group.to_ascii_lowercase())
                    .or_insert_with(|| line.text());
            }
        }
        Self { groups }
    }

    /// The label of a line: its group's if it has one, else the first TYPE
    /// that names a kind rather than a format.
    pub(super) fn label(&self, line: &Line) -> String {
        if !line.group.is_empty() {
            if let Some(label) = self.groups.get(&line.group.to_ascii_lowercase()) {
                return label_word(label);
            }
        }
        let types = line.types();
        [
            "cell", "mobile", "work", "home", "fax", "pager", "main", "other",
        ]
        .into_iter()
        .find(|kind| types.iter().any(|given| given == kind))
        .map_or_default(label_word)
    }
}
