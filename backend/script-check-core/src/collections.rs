//! A collection used like the list of its entries.

use alloc::{
    string::{String, ToString},
    vec::Vec,
};

use losos_documents_core::app_source::{Names, Problem, SourceText};
use oxc::ast::ast::{BindingPattern, Expression, VariableDeclarator};
use oxc::ast::AstKind;
use oxc::semantic::Semantic;
use oxc::span::{GetSpan, Span};

use crate::Found;

pub(crate) struct Collections;

impl Collections {
    /// Each name made by `useCollection(...)` and then used like a list
    /// (`notes.map`), once per name.
    pub(crate) fn used_as_lists(semantic: &Semantic<'_>, text: SourceText<'_>) -> Vec<Found> {
        let scoping = semantic.scoping();
        let nodes = semantic.nodes();
        let mut found: Vec<(Span, String, String)> = Vec::new();
        for symbol in scoping.symbol_ids() {
            let AstKind::VariableDeclarator(declarator) =
                nodes.kind(scoping.symbol_declaration(symbol))
            else {
                continue;
            };
            if !Self::makes_collection(declarator) {
                continue;
            }
            let misuse = scoping.get_resolved_references(symbol).find_map(|one| {
                let at = nodes.get_node(one.node_id()).span();
                let AstKind::StaticMemberExpression(member) = nodes.parent_kind(one.node_id())
                else {
                    return None;
                };
                let name = member.property.name.as_str();
                (member.object.span() == at && Names::List.has(name))
                    .then(|| (member.property.span, name.to_string()))
            });
            if let Some((at, member)) = misuse {
                found.push((at, scoping.symbol_name(symbol).to_string(), member));
            }
        }
        found.sort_by_key(|(span, ..)| span.start);
        let says = found.iter().map(|(span, name, member)| {
            let line = text.line_of(span.start);
            Found::new(*span, &Problem::NotAList { line, name, member })
        });
        says.collect()
    }

    fn makes_collection(declarator: &VariableDeclarator<'_>) -> bool {
        let Some(Expression::CallExpression(call)) = &declarator.init else {
            return false;
        };
        matches!(declarator.id, BindingPattern::BindingIdentifier(_))
            && matches!(&call.callee, Expression::Identifier(id) if id.name == "useCollection")
    }
}
