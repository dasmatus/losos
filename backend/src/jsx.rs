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
//! The same pass is the builder's check. A small model gets the shape of an
//! app right far more often than the names in it, so [`check`] reports, as
//! sentences the model can act on, what would stop the app from running: a
//! syntax error with its line, a component or a name that does not exist, an
//! import of a package the frame does not have, storage that does not work
//! in the frame, no `App` to mount.
//!
//! # What the app sees
//!
//! The compiled script runs inside a block in the frame, after these names
//! are bound: React's hooks ([`Names::Hooks`]), the LosOS components
//! ([`Names::Components`]), the data hooks and the `losos` object
//! ([`Names::Data`]). The names and the sentences are
//! `losos_documents_core::app_source`. The frame sets `window.React` and `window.LosOS`, and the wrapper reads them
//! from there. Code that declares one of those names itself (a model that
//! writes `const { useState } = React;`) shadows the outer binding, which is
//! the same thing.

use oxc::allocator::Allocator;
use oxc::ast::ast::{ExportDefaultDeclarationKind, ModuleDeclaration, Statement};
use oxc::codegen::Codegen;
use oxc::diagnostics::LabeledSpan;
use oxc::parser::Parser;
use oxc::semantic::{ScopeFlags, SemanticBuilder, SymbolFlags};
use oxc::span::{GetSpan, SourceType, Span};
use oxc::transformer::{JsxRuntime, TransformOptions, Transformer};

pub use losos_documents_core::app_source::Checked;
use losos_documents_core::app_source::{Names, Problem, SourceText};

/// The compiler's side of a check.
struct Jsx;

impl Jsx {
    /// The syntax errors of `source`, as a failed check; `None` when it parses.
    fn syntax(source: &str) -> Option<Checked> {
        let text = SourceText(source);
        let mut problems = Vec::new();
        let allocator = Allocator::default();
        let parsed = Parser::new(&allocator, source, SourceType::jsx()).parse();
        if !parsed.diagnostics.is_empty() {
            for diagnostic in parsed.diagnostics.iter().take(3) {
                let start = diagnostic
                    .labels
                    .as_ref()
                    .first()
                    .map_or(0, LabeledSpan::offset);
                let line = text.line_of(start);
                problems.push(
                    Problem::Syntax {
                        line,
                        message: &diagnostic.message,
                        text: &text.line_text(line),
                    }
                    .to_string(),
                );
            }
            if problems.is_empty() {
                problems.push(Problem::NotJsx.to_string());
            }
            return Some(Checked {
                code: None,
                problems,
            });
        }
        None
    }

    /// Replace a span with spaces, newlines kept, so every line keeps its number.
    fn blank(text: &mut [u8], span: Span) {
        let (start, end) = (span.start as usize, (span.end as usize).min(text.len()));
        for b in &mut text[start..end] {
            if *b != b'\n' {
                *b = b' ';
            }
        }
    }

    /// Drop what a frame without modules cannot have: imports, and the
    /// `export` words in front of declarations. An import of anything but React
    /// or LosOS is a problem as well, since the names it brings do not exist.
    fn strip_module(source: &str, problems: &mut Vec<String>) -> Option<String> {
        let allocator = Allocator::default();
        let parsed = Parser::new(&allocator, source, SourceType::jsx()).parse();
        if !parsed.diagnostics.is_empty() {
            return None;
        }
        let mut text = source.as_bytes().to_vec();
        for statement in &parsed.program.body {
            let Some(module) = statement.as_module_declaration() else {
                continue;
            };
            match module {
                ModuleDeclaration::ImportDeclaration(import) => {
                    let package = import.source.value.as_str().unwrap_or("");
                    if !Names::is_known_package(package) {
                        let line = SourceText(source).line_of(import.span.start);
                        problems.push(Problem::Package { line, package }.to_string());
                    }
                    Jsx::blank(&mut text, import.span);
                }
                ModuleDeclaration::ExportDefaultDeclaration(export) => match &export.declaration {
                    ExportDefaultDeclarationKind::FunctionDeclaration(f) => {
                        Jsx::blank(&mut text, Span::new(export.span.start, f.span.start));
                    }
                    ExportDefaultDeclarationKind::ClassDeclaration(c) => {
                        Jsx::blank(&mut text, Span::new(export.span.start, c.span.start));
                    }
                    _ => Jsx::blank(&mut text, export.span),
                },
                ModuleDeclaration::ExportDeclaration(export) => {
                    Jsx::blank(
                        &mut text,
                        Span::new(export.span.start, export.declaration.span().start),
                    );
                }
                ModuleDeclaration::ExportNamedDeclaration(export) => {
                    Jsx::blank(&mut text, export.span);
                }
                other => Jsx::blank(&mut text, other.span()),
            }
        }
        String::from_utf8(text).ok()
    }

    /// The top-level names the code declares.
    fn top_level_names(program: &oxc::ast::ast::Program<'_>) -> Vec<String> {
        let mut names = Vec::new();
        for statement in &program.body {
            match statement {
                Statement::FunctionDeclaration(f) => {
                    if let Some(id) = &f.id {
                        names.push(id.name.to_string());
                    }
                }
                Statement::ClassDeclaration(c) => {
                    if let Some(id) = &c.id {
                        names.push(id.name.to_string());
                    }
                }
                Statement::VariableDeclaration(v) => {
                    for d in &v.declarations {
                        names.extend(
                            d.id.get_binding_identifiers()
                                .iter()
                                .map(|b| b.name.to_string()),
                        );
                    }
                }
                _ => {}
            }
        }
        names
    }

    /// A `const`, `let` or class read before the line that makes it, in the
    /// same function, as (line used, line made, name), in line order. Such a
    /// read throws the moment the function runs, and a small model's fix
    /// writes it often. A read inside a function written further up is left
    /// alone: that function may run only once the name is made.
    fn used_before_made(
        semantic: &oxc::semantic::Semantic<'_>,
        source: SourceText<'_>,
    ) -> Vec<(usize, usize, String)> {
        let scoping = semantic.scoping();
        let nodes = semantic.nodes();
        let body_of = |scope| {
            scoping
                .scope_ancestors(scope)
                .find(|&s| {
                    let flags = scoping.scope_flags(s);
                    flags.is_function() || flags.contains(ScopeFlags::Top)
                })
                .unwrap_or(scope)
        };
        let mut found = Vec::new();
        for symbol in scoping.symbol_ids() {
            let flags = scoping.symbol_flags(symbol);
            if !flags.intersects(SymbolFlags::BlockScopedVariable | SymbolFlags::Class) {
                continue;
            }
            let made = scoping.symbol_span(symbol).start;
            let body = body_of(scoping.symbol_scope_id(symbol));
            let early = scoping.get_resolved_references(symbol).find_map(|r| {
                let node = nodes.get_node(r.node_id());
                (node.span().start < made && body_of(node.scope_id()) == body)
                    .then(|| node.span().start)
            });
            if let Some(used) = early {
                found.push((
                    source.line_of(used),
                    source.line_of(made),
                    scoping.symbol_name(symbol).to_string(),
                ));
            }
        }
        found.sort();
        found
    }

    /// A name made by `useCollection(...)` and then used like a list
    /// (`notes.map`), as (line, name, member), in line order, once per name.
    fn collection_used_as_list(
        semantic: &oxc::semantic::Semantic<'_>,
        source: SourceText<'_>,
    ) -> Vec<(usize, String, String)> {
        use oxc::ast::ast::{BindingPattern, Expression};
        use oxc::ast::AstKind;
        let scoping = semantic.scoping();
        let nodes = semantic.nodes();
        let mut found = Vec::new();
        for symbol in scoping.symbol_ids() {
            let AstKind::VariableDeclarator(declarator) =
                nodes.kind(scoping.symbol_declaration(symbol))
            else {
                continue;
            };
            if !matches!(declarator.id, BindingPattern::BindingIdentifier(_)) {
                continue;
            }
            let Some(Expression::CallExpression(call)) = &declarator.init else {
                continue;
            };
            if !matches!(&call.callee, Expression::Identifier(id) if id.name == "useCollection") {
                continue;
            }
            let misuse = scoping.get_resolved_references(symbol).find_map(|r| {
                let at = nodes.get_node(r.node_id()).span();
                match nodes.parent_kind(r.node_id()) {
                    AstKind::StaticMemberExpression(member)
                        if member.object.span() == at
                            && Names::List.has(member.property.name.as_str()) =>
                    {
                        Some((at.start, member.property.name.to_string()))
                    }
                    _ => None,
                }
            });
            if let Some((at, member)) = misuse {
                found.push((
                    source.line_of(at),
                    scoping.symbol_name(symbol).to_string(),
                    member,
                ));
            }
        }
        found.sort();
        found
    }
}

/// Check an app's source and compile it.
#[must_use]
pub fn check(source: &str) -> Checked {
    let mut problems = Vec::new();
    if source.trim().is_empty() {
        return Checked::stopped(&Problem::Empty);
    }

    // Syntax first: nothing else can be said about code that does not parse.
    if let Some(broken) = Jsx::syntax(source) {
        return broken;
    }

    let Some(stripped) = Jsx::strip_module(source, &mut problems) else {
        return Checked::stopped(&Problem::NotJsx);
    };

    let text = SourceText(&stripped);
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, &stripped, SourceType::jsx()).parse();
    if !parsed.diagnostics.is_empty() {
        return Checked::stopped(&Problem::NotJsx);
    }
    let mut program = parsed.program;

    let declared = Jsx::top_level_names(&program);
    let entry = Names::entry(&declared);
    if entry.is_none() {
        problems.push(Problem::NoEntry.to_string());
    }

    let semantic = SemanticBuilder::new()
        .with_build_nodes(true)
        .build(&program)
        .semantic;
    for (used, made, name) in Jsx::used_before_made(&semantic, text) {
        let name = &name;
        problems.push(Problem::UsedEarly { used, made, name }.to_string());
    }
    for (line, name, member) in Jsx::collection_used_as_list(&semantic, text) {
        let (name, member) = (&name, &member);
        problems.push(Problem::NotAList { line, name, member }.to_string());
    }
    let scoping = semantic.into_scoping();
    let used = scoping.root_unresolved_references().keys();
    problems.extend(text.unknown_names(used.map(ToString::to_string)));
    problems.extend(text.unknown_members());

    let mut options = TransformOptions::default();
    options.jsx.runtime = JsxRuntime::Classic;
    let transformed = Transformer::new(&allocator, std::path::Path::new("app.jsx"), &options)
        .build_with_scoping(scoping, &mut program);
    if !transformed.diagnostics.is_empty() {
        let line = transformed
            .diagnostics
            .first()
            .and_then(|d| d.labels.as_ref().first())
            .map_or(1, |label| text.line_of(label.offset()));
        let message = &transformed.diagnostics[0].message;
        problems.push(Problem::Compile { line, message }.to_string());
        return Checked {
            code: None,
            problems,
        };
    }
    let body = Codegen::new().build(&program).code;
    let code = entry.map(|entry| Checked::mounted(&body, entry));
    Checked { code, problems }
}

#[cfg(test)]
mod tests;
