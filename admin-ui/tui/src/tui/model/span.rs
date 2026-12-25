//! A run of text in one colour.

use super::Span;
use crate::theme::C;

impl Span {
    pub fn raw(text: impl Into<String>) -> Span {
        Span {
            text: text.into(),
            ..Span::default()
        }
    }

    pub fn new(text: impl Into<String>, color: C) -> Span {
        Span {
            text: text.into(),
            color: Some(color),
            ..Span::default()
        }
    }

    /// Whether it is drawn in bold.
    #[must_use]
    pub const fn is_bold(&self) -> bool {
        self.bold
    }

    #[must_use]
    pub fn bold(mut self) -> Span {
        self.bold = true;
        self
    }

    #[must_use]
    pub fn on(mut self, bg: C) -> Span {
        self.bg = Some(bg);
        self
    }
}
