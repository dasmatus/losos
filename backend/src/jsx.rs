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
//! are bound: React's hooks ([`HOOKS`]), the LosOS components
//! ([`COMPONENTS`]), the data hooks and the `losos` object ([`DATA`]). The
//! frame sets `window.React` and `window.LosOS`, and the wrapper reads them
//! from there. Code that declares one of those names itself (a model that
//! writes `const { useState } = React;`) shadows the outer binding, which is
//! the same thing.

use oxc::allocator::Allocator;
use oxc::ast::ast::{ExportDefaultDeclarationKind, ModuleDeclaration, Statement};
use oxc::codegen::Codegen;
use oxc::diagnostics::LabeledSpan;
use oxc::parser::Parser;
use oxc::semantic::{ScopeFlags, Scoping, SemanticBuilder, SymbolFlags};
use oxc::span::{GetSpan, SourceType, Span};
use oxc::transformer::{JsxRuntime, TransformOptions, Transformer};
use serde::Serialize;

/// React's hooks and helpers, bound before the app's code.
pub const HOOKS: &[&str] = &[
    "useState",
    "useEffect",
    "useMemo",
    "useRef",
    "useCallback",
    "useReducer",
    "useLayoutEffect",
    "Fragment",
];

/// The LosOS components (`admin-ui/app/src/app-frame/ui.tsx`).
pub const COMPONENTS: &[&str] = &[
    "Page", "Card", "Stack", "Row", "Text", "Heading", "Button", "Input", "TextArea", "Select",
    "Checkbox", "Badge", "Progress", "Stat", "Table", "Empty",
];

/// The data hooks and the box (`admin-ui/app/src/app-frame/data.ts`).
pub const DATA: &[&str] = &["useCollection", "useStored", "losos"];

/// What a browser gives every script, as far as an app has any business
/// with it. A name outside this list, the three above and the app's own is
/// a mistake.
const BROWSER: &[&str] = &[
    "React",
    "window",
    "document",
    "console",
    "globalThis",
    "Math",
    "Date",
    "JSON",
    "Intl",
    "Number",
    "String",
    "Boolean",
    "Array",
    "Object",
    "Symbol",
    "BigInt",
    "Map",
    "Set",
    "WeakMap",
    "WeakSet",
    "Promise",
    "RegExp",
    "Error",
    "TypeError",
    "RangeError",
    "Infinity",
    "NaN",
    "undefined",
    "isNaN",
    "isFinite",
    "parseInt",
    "parseFloat",
    "encodeURIComponent",
    "decodeURIComponent",
    "encodeURI",
    "decodeURI",
    "fetch",
    "Response",
    "Headers",
    "URL",
    "URLSearchParams",
    "AbortController",
    "setTimeout",
    "clearTimeout",
    "setInterval",
    "clearInterval",
    "requestAnimationFrame",
    "cancelAnimationFrame",
    "queueMicrotask",
    "structuredClone",
    "crypto",
    "navigator",
    "performance",
    "Blob",
    "File",
    "FileReader",
    "TextEncoder",
    "TextDecoder",
    "Audio",
    "Image",
    "Event",
    "KeyboardEvent",
    "Notification",
    "atob",
    "btoa",
];

/// What does not work inside the frame, and what to use instead.
const UNUSABLE: &[(&str, &str)] = &[
    (
        "localStorage",
        "keep data with useCollection or useStored instead",
    ),
    (
        "sessionStorage",
        "keep data with useCollection or useStored instead",
    ),
    (
        "indexedDB",
        "keep data with useCollection or useStored instead",
    ),
    (
        "alert",
        "show the message in the page, for example in a <Text>",
    ),
    ("confirm", "show a second button that confirms instead"),
    ("prompt", "use an <Input> in the page instead"),
];

/// Packages an import may name without it being a mistake: React itself
/// and LosOS. Their names are in scope anyway, so the import is dropped.
fn is_known_package(source: &str) -> bool {
    matches!(source, "react" | "react-dom" | "react-dom/client" | "losos")
        || source.starts_with("@losos/")
        || source.starts_with("losos/")
}

/// The name the frame mounts.
pub const ENTRY: &str = "App";

/// A checked app: the script the frame runs, or the problems that stop it
/// from being made, and the problems that would stop it from running.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Checked {
    /// The compiled script, when the source parses.
    pub code: Option<String>,
    /// Each one a sentence, for the owner and for the model's second turn.
    pub problems: Vec<String>,
}

impl Checked {
    #[must_use]
    pub fn ok(&self) -> bool {
        self.code.is_some() && self.problems.is_empty()
    }

    /// The syntax errors of `source`, as a failed check; `None` when it parses.
    fn syntax(source: &str) -> Option<Self> {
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
                let line = line_of(source, start);
                problems.push(format!(
                    "Line {line} has a syntax error ({}): {}",
                    diagnostic.message.trim_end_matches('.'),
                    line_text(source, line)
                ));
            }
            if problems.is_empty() {
                problems.push("The code does not parse as JSX.".into());
            }
            return Some(Checked {
                code: None,
                problems,
            });
        }
        None
    }

    /// What `problems` gets for each name the app uses but nothing makes.
    fn unknown_names(scoping: &Scoping, stripped: &str, problems: &mut Vec<String>) {
        let mut unknown: Vec<(usize, String)> = scoping
            .root_unresolved_references()
            .keys()
            .map(ToString::to_string)
            .filter(|name| {
                !HOOKS.contains(&name.as_str())
                    && !COMPONENTS.contains(&name.as_str())
                    && !DATA.contains(&name.as_str())
                    && !BROWSER.contains(&name.as_str())
            })
            .map(|name| (first_use(stripped, &name).unwrap_or(0), name))
            .collect();
        unknown.sort();
        for (line, name) in unknown {
            let at = if line > 0 {
                format!("Line {line}: ")
            } else {
                String::new()
            };
            if let Some((_, instead)) = UNUSABLE.iter().find(|(known, _)| *known == name) {
                problems.push(format!(
                    "{at}{name} does not work in an app on the box; {instead}."
                ));
            } else if is_component_name(&name) {
                problems.push(format!(
                "{at}there is no component called {name}. The components are {}. Use one of them or plain HTML elements, or write function {name}() yourself.",
                COMPONENTS.join(", ")
            ));
            } else if name.starts_with("use") {
                problems.push(format!(
                    "{at}there is no hook called {name}. Use {} or {}.",
                    HOOKS[..5].join(", "),
                    DATA[..2].join(" or ")
                ));
            } else {
                problems.push(format!(
                    "{at}{name} is used but never defined. Define it, or use a name that exists."
                ));
            }
        }
    }
}

/// The line, from 1, that a byte offset is on.
fn line_of(source: &str, offset: u32) -> usize {
    let end = (offset as usize).min(source.len());
    source[..end].matches('\n').count() + 1
}

/// The text of a line, trimmed and cut short, for a sentence about it.
fn line_text(source: &str, line: usize) -> String {
    let text = source.lines().nth(line - 1).unwrap_or("").trim();
    if text.chars().count() > 80 {
        let cut: String = text.chars().take(77).collect();
        format!("{cut}...")
    } else {
        text.to_string()
    }
}

/// The first place a name stands as a word in the source, as a line.
fn first_use(source: &str, name: &str) -> Option<usize> {
    let bytes = source.as_bytes();
    let word = |b: u8| b.is_ascii_alphanumeric() || b == b'_' || b == b'$';
    let mut from = 0;
    while let Some(at) = source[from..].find(name) {
        let start = from + at;
        let end = start + name.len();
        let before = start == 0 || !word(bytes[start - 1]);
        let after = end >= bytes.len() || !word(bytes[end]);
        if before && after {
            return Some(line_of(source, u32::try_from(start).unwrap_or(u32::MAX)));
        }
        from = end;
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
                if !is_known_package(package) {
                    problems.push(format!(
                        "Line {}: the app imports \"{package}\", but apps cannot use packages. Use only React's hooks and the LosOS components, without any import.",
                        line_of(source, import.span.start)
                    ));
                }
                blank(&mut text, import.span);
            }
            ModuleDeclaration::ExportDefaultDeclaration(export) => match &export.declaration {
                ExportDefaultDeclarationKind::FunctionDeclaration(f) => {
                    blank(&mut text, Span::new(export.span.start, f.span.start));
                }
                ExportDefaultDeclarationKind::ClassDeclaration(c) => {
                    blank(&mut text, Span::new(export.span.start, c.span.start));
                }
                _ => blank(&mut text, export.span),
            },
            ModuleDeclaration::ExportDeclaration(export) => {
                blank(
                    &mut text,
                    Span::new(export.span.start, export.declaration.span().start),
                );
            }
            ModuleDeclaration::ExportNamedDeclaration(export) => blank(&mut text, export.span),
            other => blank(&mut text, other.span()),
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

fn is_component_name(name: &str) -> bool {
    name.chars().next().is_some_and(|c| c.is_ascii_uppercase())
}

/// Check an app's source and compile it.
#[must_use]
pub fn check(source: &str) -> Checked {
    let mut problems = Vec::new();
    if source.trim().is_empty() {
        return Checked {
            code: None,
            problems: vec!["The app is empty. Write it as function App() { ... }.".into()],
        };
    }

    // Syntax first: nothing else can be said about code that does not parse.
    if let Some(broken) = Checked::syntax(source) {
        return broken;
    }

    let Some(stripped) = strip_module(source, &mut problems) else {
        return Checked {
            code: None,
            problems: vec!["The code does not parse as JSX.".into()],
        };
    };

    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, &stripped, SourceType::jsx()).parse();
    if !parsed.diagnostics.is_empty() {
        return Checked {
            code: None,
            problems: vec!["The code does not parse as JSX.".into()],
        };
    }
    let mut program = parsed.program;

    let declared = top_level_names(&program);
    let entry = if declared.iter().any(|n| n == ENTRY) {
        Some(ENTRY.to_string())
    } else {
        // A model that names the component after the app (`TodoApp`) is
        // understood: the last component declared at the top is the app.
        declared
            .iter()
            .rev()
            .find(|n| is_component_name(n))
            .cloned()
    };
    if entry.is_none() {
        problems.push("There is no App component. Write the app as function App() { ... } that returns a <Page>.".into());
    }

    let semantic = SemanticBuilder::new()
        .with_build_nodes(true)
        .build(&program)
        .semantic;
    for (used, made, name) in used_before_made(&semantic, &stripped) {
        problems.push(format!(
            "Line {used}: {name} is used before line {made}, which makes it, so the app stops as it starts. Move line {made} above line {used}."
        ));
    }
    for (line, name, member) in collection_used_as_list(&semantic, &stripped) {
        problems.push(format!(
            "Line {line}: {name} is a collection, not a list: its entries are {name}.items. Write {name}.items.{member} instead of {name}.{member}."
        ));
    }
    let scoping = semantic.into_scoping();
    Checked::unknown_names(&scoping, &stripped, &mut problems);
    for member in losos_members(&stripped) {
        problems.push(format!(
            "Line {}: losos.{member} does not exist. losos has only metric, lang and user.",
            first_use(&stripped, &format!("losos.{member}")).unwrap_or(1)
        ));
    }

    let mut options = TransformOptions::default();
    options.jsx.runtime = JsxRuntime::Classic;
    let transformed = Transformer::new(&allocator, std::path::Path::new("app.jsx"), &options)
        .build_with_scoping(scoping, &mut program);
    if !transformed.diagnostics.is_empty() {
        let line = transformed
            .diagnostics
            .first()
            .and_then(|d| d.labels.as_ref().first())
            .map_or(1, |l| line_of(&stripped, l.offset()));
        problems.push(format!(
            "Line {line}: {}",
            transformed.diagnostics[0].message.trim_end_matches('.')
        ));
        return Checked {
            code: None,
            problems,
        };
    }
    let body = Codegen::new().build(&program).code;
    let code = entry.map(|entry| wrap(&body, &entry));
    Checked { code, problems }
}

/// A `const`, `let` or class read before the line that makes it, in the
/// same function, as (line used, line made, name), in line order. Such a
/// read throws the moment the function runs (`const [child] =
/// useState(children[0])` above `const children = [...]`), and a small
/// model's fix writes it often. A read inside a function written further up
/// is left alone: that function may run only once the name is made.
fn used_before_made(
    semantic: &oxc::semantic::Semantic<'_>,
    source: &str,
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
                line_of(source, used),
                line_of(source, made),
                scoping.symbol_name(symbol).to_string(),
            ));
        }
    }
    found.sort();
    found
}

/// What a list has and a collection does not: `useCollection` gives an
/// object with `items` and the writes, and a small model often sorts or maps
/// the object itself, which stops the app as it starts.
const LIST_MEMBERS: &[&str] = &[
    "map", "filter", "sort", "find", "reduce", "forEach", "length", "slice", "some", "every",
    "includes",
];

/// A name made by `useCollection(...)` and then used like a list
/// (`notes.map`), as (line, name, member), in line order, once per name.
fn collection_used_as_list(
    semantic: &oxc::semantic::Semantic<'_>,
    source: &str,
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
                        && LIST_MEMBERS.contains(&member.property.name.as_str()) =>
                {
                    Some((at.start, member.property.name.to_string()))
                }
                _ => None,
            }
        });
        if let Some((at, member)) = misuse {
            found.push((
                line_of(source, at),
                scoping.symbol_name(symbol).to_string(),
                member,
            ));
        }
    }
    found.sort();
    found
}

/// The compiled app inside the bindings it was promised, mounted.
fn wrap(body: &str, entry: &str) -> String {
    format!(
        "(function () {{\n\"use strict\";\nconst {{ {hooks} }} = window.React;\nconst {{ {components} }} = window.LosOS.ui;\nconst {{ {data} }} = window.LosOS;\n{{\n{body}\nwindow.LosOS.mount({entry});\n}}\n}})();\n",
        hooks = HOOKS.join(", "),
        components = COMPONENTS.join(", "),
        data = DATA.join(", "),
    )
}

/// `losos.x` members the frame's object does not have.
fn losos_members(source: &str) -> Vec<String> {
    const MEMBERS: [&str; 3] = ["metric", "lang", "user"];
    let bytes = source.as_bytes();
    let mut found: Vec<String> = Vec::new();
    let mut from = 0;
    while let Some(at) = source[from..].find("losos.") {
        let start = from + at;
        from = start + "losos.".len();
        let word_before = start > 0
            && (bytes[start - 1].is_ascii_alphanumeric()
                || bytes[start - 1] == b'_'
                || bytes[start - 1] == b'.');
        if word_before {
            continue;
        }
        let member: String = source[from..]
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        if !member.is_empty() && !MEMBERS.contains(&member.as_str()) && !found.contains(&member) {
            found.push(member);
        }
    }
    found
}

#[cfg(test)]
mod tests;
