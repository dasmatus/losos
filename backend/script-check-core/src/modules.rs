//! What a frame without modules cannot have: imports, and the `export`
//! words in front of declarations.

use alloc::{
    string::{String, ToString},
    vec::Vec,
};

use losos_documents_core::app_source::{Names, Problem, SourceText};
use oxc::allocator::Allocator;
use oxc::ast::ast::{ExportDefaultDeclarationKind, ModuleDeclaration};
use oxc::parser::Parser;
use oxc::span::{GetSpan, SourceType, Span};

use crate::Found;

/// A source with those words written over, every offset kept.
pub(crate) struct Stripped {
    text: Vec<u8>,
    found: Vec<Found>,
}

impl Stripped {
    /// An import of anything but React or LosOS is a mistake as well, since
    /// the names it brings do not exist. `None` when it does not parse.
    pub(crate) fn of(source: &str) -> Option<(String, Vec<Found>)> {
        let allocator = Allocator::default();
        let parsed = Parser::new(&allocator, source, SourceType::jsx()).parse();
        if !parsed.diagnostics.is_empty() {
            return None;
        }
        let mut stripped = Stripped {
            text: source.as_bytes().to_vec(),
            found: Vec::new(),
        };
        for statement in &parsed.program.body {
            if let Some(module) = statement.as_module_declaration() {
                stripped.declaration(source, module);
            }
        }
        let text = String::from_utf8(stripped.text).ok()?;
        Some((text, stripped.found))
    }

    fn declaration(&mut self, source: &str, module: &ModuleDeclaration<'_>) {
        let whole = module.span();
        let kept = match module {
            ModuleDeclaration::ImportDeclaration(import) => {
                let package = import.source.value.as_str().unwrap_or("").to_string();
                if !Names::is_known_package(&package) {
                    let line = SourceText::new(source).line_of(whole.start);
                    let package = &package;
                    self.found
                        .push(Found::new(whole, &Problem::Package { line, package }));
                }
                None
            }
            ModuleDeclaration::ExportDefaultDeclaration(export) => match &export.declaration {
                ExportDefaultDeclarationKind::FunctionDeclaration(function) => {
                    Some(function.span.start)
                }
                ExportDefaultDeclarationKind::ClassDeclaration(class) => Some(class.span.start),
                _ => None,
            },
            ModuleDeclaration::ExportDeclaration(export) => Some(export.declaration.span().start),
            _ => None,
        };
        self.blank(Span::new(whole.start, kept.unwrap_or(whole.end)));
    }

    /// Spaces over a span, newlines kept, so every line keeps its number.
    fn blank(&mut self, span: Span) {
        let end = (span.end as usize).min(self.text.len());
        for byte in &mut self.text[span.start as usize..end] {
            if *byte != b'\n' {
                *byte = b' ';
            }
        }
    }
}
