//! The names a script gives itself, and where each can be used.

use alloc::{vec, vec::Vec};
use core::ops::Range;

use crate::reader::Reader;
use crate::token::Shape;

mod pattern;

use pattern::Pattern;

/// From a value to a part of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Step<'a> {
    Member(&'a str),
    Place(usize),
    /// One of a list's items.
    Each,
}

/// Where a name's value comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Source {
    /// The value that starts at this piece.
    Value(usize),
    /// An argument of the function that starts at this piece.
    Argument {
        function: usize,
        place: usize,
    },
    Function,
    Unknown,
}

#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(get(name, source, path))]
pub(crate) struct Own<'a> {
    name: &'a str,
    /// The pieces it can be used in.
    scope: Range<usize>,
    source: Source,
    path: Vec<Step<'a>>,
}

#[derive(Debug)]
pub(crate) struct Names<'a> {
    all: Vec<Own<'a>>,
}

impl<'a> Names<'a> {
    pub(crate) fn of(reader: &Reader<'a>) -> Names<'a> {
        let mut names = Names { all: Vec::new() };
        for (index, token) in reader.tokens().iter().enumerate() {
            if token.shape() == Shape::Arrow {
                names.arrow(reader, index);
            } else if token.shape() == Shape::Word && reader.is_code(index) {
                match token.text() {
                    "const" | "let" | "var" => names.variable(reader, index),
                    "function" => names.function(reader, index),
                    "class" | "catch" => names.other(reader, index),
                    _ => {}
                }
            }
        }
        names
    }

    /// The names that can be used at a piece, the innermost and newest first.
    pub(crate) fn at(&self, index: usize) -> Vec<&Own<'a>> {
        let here = |own: &&Own<'a>| own.scope.contains(&index);
        let mut found: Vec<&Own<'a>> = self.all.iter().rev().filter(here).collect();
        found.sort_by_key(|own| own.scope.len());
        found
    }

    pub(crate) fn find(&self, name: &str, index: usize) -> Option<&Own<'a>> {
        self.at(index).into_iter().find(|own| own.name == name)
    }

    /// The block around a piece.
    fn block(reader: &Reader<'a>, index: usize) -> Range<usize> {
        let mut open = reader.around(index);
        while let Some(at) = open {
            if reader.token(at).is_some_and(|token| token.is('{')) {
                return at..reader.end_of(at) + 1;
            }
            open = reader.around(at);
        }
        0..usize::MAX
    }

    fn variable(&mut self, reader: &Reader<'a>, index: usize) {
        let from = index + 1;
        let end = Pattern::end(reader, from);
        // `for (const one of list)`: its names go with the loop's block.
        let of = reader.token(end).is_some_and(|token| token.is_word("of"));
        let scope = match reader.around(index) {
            Some(open) if of => index..Self::body(reader, reader.end_of(open) + 1),
            _ => Self::block(reader, index),
        };
        let valued = of || reader.token(end).is_some_and(|token| token.is('='));
        let source = if valued {
            Source::Value(end + 1)
        } else {
            Source::Unknown
        };
        let pattern = Pattern::new(reader, scope, source);
        let path = if of { vec![Step::Each] } else { Vec::new() };
        pattern.read(from, &path, &mut self.all);
    }

    fn function(&mut self, reader: &Reader<'a>, index: usize) {
        let named = reader
            .token(index + 1)
            .filter(|token| token.shape() == Shape::Word);
        if let Some(name) = named {
            self.all.push(Own {
                name: name.text(),
                scope: Self::block(reader, index),
                source: Source::Function,
                path: Vec::new(),
            });
        }
        let open = index + 1 + usize::from(named.is_some());
        if reader.token(open).is_some_and(|token| token.is('(')) {
            let scope = open..Self::body(reader, reader.end_of(open) + 1);
            self.arguments(reader, open, &scope, index);
        }
    }

    fn arrow(&mut self, reader: &Reader<'a>, index: usize) {
        let Some(last) = index.checked_sub(1) else {
            return;
        };
        let Some(token) = reader.token(last) else {
            return;
        };
        let end = Self::body(reader, index + 1);
        if token.is(')') {
            if let Some(open) = reader.half(last) {
                self.arguments(reader, open, &(open..end), open);
            }
        } else if token.shape() == Shape::Word {
            let source = Source::Argument {
                function: last,
                place: 0,
            };
            let pattern = Pattern::new(reader, last..end, source);
            pattern.read(last, &[], &mut self.all);
        }
    }

    /// `class Name` and `catch (error)`.
    fn other(&mut self, reader: &Reader<'a>, index: usize) {
        let catches = reader
            .token(index)
            .is_some_and(|token| token.is_word("catch"));
        let from = index + 1 + usize::from(catches);
        let scope = match reader.around(from) {
            Some(open) if catches => from..Self::body(reader, reader.end_of(open) + 1),
            _ => Self::block(reader, index),
        };
        let source = Source::Unknown;
        Pattern::new(reader, scope, source).read(from, &[], &mut self.all);
    }

    fn arguments(
        &mut self,
        reader: &Reader<'a>,
        open: usize,
        scope: &Range<usize>,
        function: usize,
    ) {
        let mut at = open + 1;
        let end = reader.end_of(open);
        for place in 0.. {
            if at >= end {
                return;
            }
            let source = Source::Argument { function, place };
            let scope = scope.clone();
            Pattern::new(reader, scope, source).read(at, &[], &mut self.all);
            at = Pattern::next(reader, open, at);
        }
    }

    /// Where the body that starts at a piece ends.
    fn body(reader: &Reader<'a>, from: usize) -> usize {
        if reader.token(from).is_some_and(|token| token.is('{')) {
            return reader.end_of(from) + 1;
        }
        let open = from.checked_sub(1).and_then(|before| reader.around(before));
        open.map_or(usize::MAX, |open| reader.end_of(open))
    }
}
