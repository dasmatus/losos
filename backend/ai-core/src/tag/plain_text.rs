//! Text from a program or a page the box does not trust.

use alloc::string::String;

/// Such a text, as it came.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(names(value), new)]
pub struct PlainText<'a>(&'a str);

impl PlainText<'_> {
    /// The text without control characters, line breaks and tabs aside, at
    /// most `most` characters. Never HTML, never passed to a shell.
    #[must_use]
    pub fn bounded(self, most: usize) -> String {
        self.0
            .chars()
            .filter(|c| !c.is_control() || *c == '\n' || *c == '\t')
            .take(most)
            .collect()
    }

    #[must_use]
    pub fn has_control(self) -> bool {
        self.0.chars().any(char::is_control)
    }
}

#[cfg(test)]
mod tests;
