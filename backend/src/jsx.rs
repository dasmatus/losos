//! An app the owner keeps on the box, as code: one React component in JSX,
//! checked and compiled here.
//!
//! The builder's model writes an app as JSX (`app-prompt.md` in ai-core), and
//! an owner may edit that by hand. Either way the text has to become a script
//! the app frame can run (`admin-ui/app/public/app-frame/`), and the frame
//! has no compiler: its policy allows the app's own script and nothing that
//! evaluates more. So the box compiles it, once, when the app is written,
//! with oxc, and keeps both the source and the script.
//!
//! What would stop the app from running is found by [`AppCheck`]
//! (`backend/script-check-core`), which the page's code editor and
//! `losos lsp` ask too.
//!
//! # What the app sees
//!
//! The compiled script runs inside a block in the frame, after these names
//! are bound: React's hooks, the LosOS components, the data hooks and the
//! `losos` object. The names and the sentences are
//! `losos_documents_core::app_source`. The frame sets `window.React` and `window.LosOS`, and the wrapper reads them
//! from there. Code that declares one of those names itself (a model that
//! writes `const { useState } = React;`) shadows the outer binding, which is
//! the same thing.

use losos_script_check_core::{AppCheck, Found};
use oxc::allocator::Allocator;
use oxc::codegen::Codegen;
use oxc::parser::Parser;
use oxc::semantic::SemanticBuilder;
use oxc::span::SourceType;
use oxc::transformer::{JsxRuntime, TransformOptions, Transformer};

pub use losos_documents_core::app_source::Checked;
use losos_documents_core::app_source::{Problem, SourceText};

/// The compiler's side of a check.
struct Jsx;

impl Jsx {
    /// The browser's script of an app that parses, or what the compiler
    /// says against it.
    fn compile(script: &str) -> Result<String, String> {
        let allocator = Allocator::default();
        let parsed = Parser::new(&allocator, script, SourceType::jsx()).parse();
        let mut program = parsed.program;
        let scoping = SemanticBuilder::new()
            .build(&program)
            .semantic
            .into_scoping();
        let mut options = TransformOptions::default();
        options.jsx.runtime = JsxRuntime::Classic;
        let transformed = Transformer::new(&allocator, std::path::Path::new("app.jsx"), &options)
            .build_with_scoping(scoping, &mut program);
        if let Some(diagnostic) = transformed.diagnostics.first() {
            let label = diagnostic.labels.as_ref().first();
            let line = label.map_or(1, |label| SourceText::new(script).line_of(label.offset()));
            let message = &diagnostic.message;
            return Err(Problem::Compile { line, message }.to_string());
        }
        Ok(Codegen::new().build(&program).code)
    }
}

/// Check an app's source and compile it.
#[must_use]
pub fn check(source: &str) -> Checked {
    let check = AppCheck::of(source);
    let mut problems: Vec<String> = check.found().iter().map(Found::says).cloned().collect();
    let Some(script) = check.script() else {
        return Checked::new(None, problems);
    };
    match Jsx::compile(script) {
        Ok(body) => {
            let entry = check.entry().as_ref();
            Checked::new(entry.map(|entry| Checked::mounted(&body, entry)), problems)
        }
        Err(says) => {
            problems.push(says);
            Checked::new(None, problems)
        }
    }
}

#[cfg(test)]
mod tests;
