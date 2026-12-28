//! One mistake, and where it stands.

use alloc::string::{String, ToString};
use core::ops::Range;

use losos_documents_core::app_source::Problem;
use oxc::span::Span;

/// A mistake. Its place is in bytes of the source.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct Found {
    range: Range<usize>,
    /// With its line, for a reader who does not see the place.
    says: String,
    /// Without it, for an editor that marks the place.
    bare: String,
}

impl Found {
    pub(crate) fn new(span: Span, problem: &Problem<'_>) -> Found {
        let says = problem.to_string();
        let bare = match problem {
            Problem::Syntax { message, .. } => message.trim_end_matches('.'),
            _ => Self::without_line(&says),
        };
        Found {
            range: span.start as usize..span.end as usize,
            bare: bare.to_string(),
            says,
        }
    }

    /// The sentence after `Line 3: `.
    fn without_line(says: &str) -> &str {
        let rest = says
            .strip_prefix("Line ")
            .map(|rest| rest.trim_start_matches(|letter: char| letter.is_ascii_digit()));
        rest.and_then(|rest| rest.strip_prefix(": "))
            .unwrap_or(says)
    }
}
