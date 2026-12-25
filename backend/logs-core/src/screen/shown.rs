//! What the journal gave for one request, as the page shows it.

use alloc::string::String;
use alloc::vec::Vec;

use losos_page::logs::Line;

/// Lines, or why there are none. A request that is no filter shows both:
/// the usual lines, and that it was none.
#[derive(Default)]
pub struct Shown {
    lines: Vec<Line>,
    older: Option<String>,
    error: Option<String>,
}

impl Shown {
    /// Nothing, for the reason `error`.
    #[must_use]
    pub fn because(error: String) -> Self {
        Self {
            error: Some(error),
            ..Self::default()
        }
    }

    /// `lines` too. `older` is the cursor of the oldest one, when the
    /// journal holds older ones.
    #[must_use]
    pub fn with_lines(self, lines: Vec<Line>, older: Option<String>) -> Self {
        Self {
            lines,
            older,
            ..self
        }
    }

    pub(crate) fn lines(&self) -> &[Line] {
        &self.lines
    }

    pub(crate) fn older(&self) -> Option<&str> {
        self.older.as_deref()
    }

    pub(crate) fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }
}
