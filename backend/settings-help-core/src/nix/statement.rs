//! The settings of a Nix file, read as far as they are written.

use alloc::vec::Vec;
use core::ops::Range;

use super::token::{Lexer, Sign, Token};

/// One `losos.<name> = <value>;`, or the start of one.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(key), copy(equals, ended), build)]
pub(super) struct Statement {
    key: Range<usize>,
    /// Where its `=` ends.
    equals: Option<usize>,
    /// What stands between the `=` and the `;`.
    value: Vec<Token>,
    ended: bool,
}

impl Statement {
    /// The option it sets, without `losos.`.
    pub(super) fn name<'a>(&self, text: &'a str) -> Option<&'a str> {
        text.get(self.key.clone())?.strip_prefix("losos.")
    }

    pub(super) fn value(&self) -> &[Token] {
        &self.value
    }

    /// Where the value stands, when there is one.
    pub(super) fn value_range(&self) -> Option<Range<usize>> {
        let first = self.value.first()?.range().start;
        Some(first..self.value.last()?.range().end)
    }

    /// From the name to the end of the value.
    pub(super) fn whole(&self) -> Range<usize> {
        let end = self.value_range().map(|value| value.end);
        self.key.start..end.or(self.equals).unwrap_or(self.key.end)
    }
}

/// The settings of a file, and what stands between them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) struct File {
    statements: Vec<Statement>,
    strays: Vec<Range<usize>>,
}

impl File {
    pub(super) fn read(text: &str) -> File {
        let tokens = Lexer::tokens(text);
        let mut file = File::default();
        let mut rest = Self::body(text, &tokens);
        while let Some((first, after)) = rest.split_first() {
            rest = match first.sign() {
                Sign::Word => file.statement(text, first, after),
                Sign::Open | Sign::Close | Sign::Semicolon => after,
                _ => {
                    file.strays.push(first.range().clone());
                    after
                }
            };
        }
        file
    }

    pub(super) fn statements(&self) -> &[Statement] {
        &self.statements
    }

    pub(super) fn strays(&self) -> &[Range<usize>] {
        &self.strays
    }

    /// What follows an optional `{ ... }:` or `_:`.
    fn body<'a>(text: &str, tokens: &'a [Token]) -> &'a [Token] {
        let colon = tokens.iter().position(|token| token.sign() == Sign::Colon);
        let Some((header, body)) = colon.and_then(|at| tokens.split_at_checked(at + 1)) else {
            return tokens;
        };
        let sets = header.iter().any(|token| token.sign() == Sign::Equals);
        let named = header.iter().any(|token| {
            let word = text.get(token.range().clone()).unwrap_or_default();
            word.starts_with("losos.")
        });
        if sets || named {
            tokens
        } else {
            body
        }
    }

    /// Takes one setting off the front. A name on a later line starts the
    /// next one, so a forgotten `;` spoils one setting and not all.
    fn statement<'a>(&mut self, text: &str, key: &Token, after: &'a [Token]) -> &'a [Token] {
        let equals = after.first().filter(|token| token.sign() == Sign::Equals);
        let rest = if equals.is_some() { &after[1..] } else { after };
        let next = |token: &Token| {
            let word = text.get(token.range().clone()).unwrap_or_default();
            word.starts_with("losos.")
        };
        let ends =
            |token: &Token| matches!(token.sign(), Sign::Semicolon | Sign::Close) || next(token);
        let end = rest.iter().position(ends).unwrap_or(rest.len());
        let (value, left) = rest.split_at(end);
        let ended = left
            .first()
            .is_some_and(|token| token.sign() == Sign::Semicolon);
        self.statements.push(
            Statement::build()
                .key(key.range().clone())
                .equals(equals.map(|token| token.range().end))
                .value(value.to_vec())
                .ended(ended)
                .done(),
        );
        if ended {
            &left[1..]
        } else {
            left
        }
    }
}
