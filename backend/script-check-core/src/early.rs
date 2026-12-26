//! A name read before the line that makes it.

use alloc::{string::ToString, vec::Vec};

use losos_documents_core::app_source::{Problem, SourceText};
use oxc::semantic::{ScopeFlags, ScopeId, Semantic, SymbolFlags};
use oxc::span::{GetSpan, Span};

use crate::Found;

pub(crate) struct Early<'s, 'a> {
    semantic: &'s Semantic<'a>,
}

impl<'s, 'a> Early<'s, 'a> {
    /// Each `const`, `let` or class read before the line that makes it, in
    /// the same function. Such a read throws the moment the function runs.
    /// A read inside a function written further up is left alone: that one
    /// may run only once the name is made.
    pub(crate) fn uses(semantic: &'s Semantic<'a>, text: SourceText<'_>) -> Vec<Found> {
        let early = Early { semantic };
        let scoping = semantic.scoping();
        let mut found: Vec<(Span, u32, alloc::string::String)> = Vec::new();
        for symbol in scoping.symbol_ids() {
            let flags = scoping.symbol_flags(symbol);
            if !flags.intersects(SymbolFlags::BlockScopedVariable | SymbolFlags::Class) {
                continue;
            }
            let made = scoping.symbol_span(symbol).start;
            let body = early.body_of(scoping.symbol_scope_id(symbol));
            let first = scoping.get_resolved_references(symbol).find_map(|one| {
                let node = semantic.nodes().get_node(one.node_id());
                let span = node.span();
                (span.start < made && early.body_of(node.scope_id()) == body).then_some(span)
            });
            if let Some(span) = first {
                found.push((span, made, scoping.symbol_name(symbol).to_string()));
            }
        }
        found.sort_by_key(|(span, ..)| span.start);
        let says = found.iter().map(|(span, made, name)| {
            let (used, made) = (text.line_of(span.start), text.line_of(*made));
            Found::new(*span, &Problem::UsedEarly { used, made, name })
        });
        says.collect()
    }

    /// The function a scope is in, or the whole source.
    fn body_of(&self, scope: ScopeId) -> ScopeId {
        let scoping = self.semantic.scoping();
        scoping
            .scope_ancestors(scope)
            .find(|above| {
                let flags = scoping.scope_flags(*above);
                flags.is_function() || flags.contains(ScopeFlags::Top)
            })
            .unwrap_or(scope)
    }
}
