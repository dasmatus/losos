//! The brackets around a place in a formula.

use alloc::{string::ToString, vec::Vec};

use losos_editor_core::{Call, Language};

use super::{Function, Shape, Sheet, Token};

/// An open bracket, and the argument being written after it.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(copy(name), get(argument, fresh))]
pub(super) struct Bracket<'a> {
    /// The name before it; a bracket around a value has none.
    name: Option<Token<'a>>,
    argument: usize,
    /// Whether the bracket or a comma is the last thing before the place.
    fresh: bool,
}

impl<'a> Bracket<'a> {
    /// The brackets still open after `before`, the innermost last.
    pub(super) fn open(before: &[Token<'a>]) -> Vec<Bracket<'a>> {
        let mut open: Vec<Bracket<'a>> = Vec::new();
        let mut last: Option<Token<'a>> = None;
        for token in before {
            let fresh = matches!(token.shape(), Shape::Open | Shape::Comma);
            match token.shape() {
                Shape::Open => open.push(Bracket {
                    name: last.filter(|last| last.shape() == Shape::Name),
                    argument: 0,
                    fresh,
                }),
                Shape::Close => {
                    open.pop();
                }
                _ => {}
            }
            if let Some(bracket) = open.last_mut() {
                bracket.argument += usize::from(token.shape() == Shape::Comma);
                bracket.fresh = fresh;
            }
            last = Some(*token);
        }
        open
    }

    pub(super) fn function(self) -> Option<Function> {
        Function::named(self.name?.text())
    }
}

impl Sheet {
    pub(super) fn called(&self, at: usize) -> Option<Call> {
        let mut tokens = self.tokens();
        tokens.retain(|token| token.to() <= at);
        let bracket = Bracket::open(&tokens).pop()?;
        let (name, function) = (bracket.name()?, bracket.function()?);
        let takes = function.takes();
        let call = Call::build()
            .at(self.place().units(name.from()))
            .name(function.name().to_string())
            .takes(takes.iter().map(ToString::to_string).collect())
            .gives(function.gives().to_string())
            .argument(bracket.argument().min(takes.len() - 1))
            .about(Some(function.about()));
        Some(call.done())
    }
}
