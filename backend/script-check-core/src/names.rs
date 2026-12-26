//! The names an app declares, and the ones it uses that nothing makes.

use alloc::{
    string::{String, ToString},
    vec::Vec,
};

use losos_documents_core::app_source::{Names, Problem, SourceText};
use oxc::ast::ast::{Program, Statement};
use oxc::semantic::Semantic;
use oxc::span::{GetSpan, Span};

use crate::Found;

pub(crate) struct AppNames;

impl AppNames {
    /// The names declared at the top.
    pub(crate) fn top_level(program: &Program<'_>) -> Vec<String> {
        let mut names = Vec::new();
        for statement in &program.body {
            match statement {
                Statement::FunctionDeclaration(function) => {
                    names.extend(function.id.as_ref().map(|id| id.name.to_string()));
                }
                Statement::ClassDeclaration(class) => {
                    names.extend(class.id.as_ref().map(|id| id.name.to_string()));
                }
                Statement::VariableDeclaration(variable) => {
                    for declarator in &variable.declarations {
                        let bound = declarator.id.get_binding_identifiers();
                        names.extend(bound.iter().map(|id| id.name.to_string()));
                    }
                }
                _ => {}
            }
        }
        names
    }

    /// Each name nothing makes, at its first use, in the order they stand.
    pub(crate) fn unknown(semantic: &Semantic<'_>, text: SourceText<'_>) -> Vec<Found> {
        let scoping = semantic.scoping();
        let used = scoping.root_unresolved_references().iter();
        let mut unknown: Vec<(Span, String)> = used
            .filter(|(name, _)| !Names::bound(name.as_str()))
            .filter_map(|(name, uses)| {
                let spans = uses.iter().map(|id| {
                    let node = scoping.get_reference(*id).node_id();
                    semantic.nodes().get_node(node).span()
                });
                Some((spans.min_by_key(|span| span.start)?, name.to_string()))
            })
            .collect();
        unknown.sort_by_key(|(span, _)| span.start);
        let says = unknown.iter().map(|(span, name)| {
            let line = Some(text.line_of(span.start));
            Found::new(*span, &Problem::Unknown { line, name })
        });
        says.collect()
    }

    /// Each `losos.x` the frame's object does not have.
    pub(crate) fn members(semantic: &Semantic<'_>, text: SourceText<'_>) -> Vec<Found> {
        let scoping = semantic.scoping();
        let uses = scoping
            .root_unresolved_references()
            .iter()
            .filter(|(name, _)| name.as_str() == "losos")
            .flat_map(|(_, uses)| uses.iter());
        let mut found: Vec<(Span, String)> = Vec::new();
        for id in uses {
            let node = scoping.get_reference(*id).node_id();
            let oxc::ast::AstKind::StaticMemberExpression(member) =
                semantic.nodes().parent_kind(node)
            else {
                continue;
            };
            let name = member.property.name.as_str();
            if !Names::Losos.has(name) && !found.iter().any(|(_, seen)| seen == name) {
                found.push((member.property.span, name.to_string()));
            }
        }
        found.sort_by_key(|(span, _)| span.start);
        let says = found.iter().map(|(span, member)| {
            let line = text.line_of(span.start);
            Found::new(*span, &Problem::LososMember { line, member })
        });
        says.collect()
    }
}
