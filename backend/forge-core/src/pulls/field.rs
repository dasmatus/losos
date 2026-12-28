//! The texts people write, and how long each may be.

use super::Refusal;
use alloc::format;

/// One text of a pull request or its review.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Title,
    Description,
    Review,
    Comment,
    /// A comment on one line of the diff.
    LineComment,
    Reply,
    Message,
}

impl Field {
    /// The most characters it may hold.
    #[must_use]
    pub fn longest(self) -> usize {
        match self {
            Field::Title => 255,
            _ => 65_536,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Field::Title => "title",
            Field::Description => "description",
            Field::Review => "review",
            Field::Comment | Field::LineComment => "comment",
            Field::Reply => "reply",
            Field::Message => "message",
        }
    }

    /// Whether the text is short enough.
    ///
    /// # Errors
    /// That it is too long.
    pub fn fits(self, text: &str) -> Result<(), Refusal> {
        let max = self.longest();
        if text.chars().count() > max {
            return Err(Refusal::bad(format!(
                "The {} is longer than {max} characters.",
                self.name()
            )));
        }
        Ok(())
    }

    /// Whether there is a text at all, and it is short enough.
    ///
    /// # Errors
    /// That it is empty or too long.
    pub fn filled(self, text: &str) -> Result<(), Refusal> {
        if text.trim().is_empty() {
            return Err(Refusal::bad(match self {
                Field::Title => "A pull request needs a title.".into(),
                Field::LineComment => "A line comment is empty.".into(),
                _ => format!("The {} is empty.", self.name()),
            }));
        }
        self.fits(text)
    }
}

#[cfg(test)]
mod tests;
