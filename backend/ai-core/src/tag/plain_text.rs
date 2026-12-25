//! Text from a program or a page the box does not trust.

use alloc::string::String;

/// Such a text, as it came.
#[derive(Debug, Clone, Copy)]
pub struct PlainText<'a>(pub &'a str);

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
mod tests {
    use super::*;

    #[test]
    fn control_characters_go_and_lines_stay() {
        assert_eq!(PlainText("a\u{7}\n\tb\u{1b}c").bounded(9), "a\n\tbc");
        assert_eq!(PlainText("ééé").bounded(2), "éé");
        assert!(PlainText("a\n").has_control() && !PlainText("a b").has_control());
    }
}
