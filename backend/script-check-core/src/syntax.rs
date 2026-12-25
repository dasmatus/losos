//! Whether a source parses.

use alloc::vec::Vec;

use losos_documents_core::app_source::{Problem, SourceText};
use oxc::allocator::Allocator;
use oxc::diagnostics::LabeledSpan;
use oxc::parser::Parser;
use oxc::span::{SourceType, Span};

use crate::Found;

/// What a source is written in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Syntax {
    /// JavaScript with tags in it, as a mini-app is.
    Jsx,
    /// What a browser runs as it stands, as a widget's scripts are.
    Script,
}

impl Syntax {
    fn source_type(self) -> SourceType {
        match self {
            Syntax::Jsx => SourceType::jsx(),
            Syntax::Script => SourceType::unambiguous(),
        }
    }

    /// The first three places a source does not parse at.
    #[must_use]
    pub fn check(self, source: &str) -> Vec<Found> {
        let text = SourceText::new(source);
        let allocator = Allocator::default();
        let parsed = Parser::new(&allocator, source, self.source_type()).parse();
        let first = parsed.diagnostics.iter().take(3);
        first
            .map(|diagnostic| {
                let label = diagnostic.labels.as_ref().first();
                let start = label.map_or(0, LabeledSpan::offset);
                let long = label.map_or(0, LabeledSpan::len);
                let line = text.line_of(start);
                let problem = Problem::Syntax {
                    line,
                    message: &diagnostic.message,
                    text: &text.line_text(line),
                };
                Found::new(Span::new(start, start + long), &problem)
            })
            .collect()
    }
}
