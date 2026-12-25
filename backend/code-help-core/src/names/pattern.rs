//! What a name is taken from: `name`, `{ a, b: c }` or `[a, b]`.

use alloc::{vec, vec::Vec};
use core::ops::Range;

use super::{Own, Source, Step};
use crate::reader::Reader;
use crate::token::{Shape, Token};

/// One pattern being read: `name`, `{ a, b: c }` or `[a, b]`.
pub(super) struct Pattern<'r, 'a> {
    reader: &'r Reader<'a>,
    scope: Range<usize>,
    source: Source,
}

impl<'r, 'a> Pattern<'r, 'a> {
    pub(super) fn new(reader: &'r Reader<'a>, scope: Range<usize>, source: Source) -> Self {
        Pattern {
            reader,
            scope,
            source,
        }
    }

    /// The piece after a pattern.
    pub(super) fn end(reader: &Reader<'a>, from: usize) -> usize {
        match reader.token(from).map(|token| token.shape()) {
            Some(Shape::Sign('{' | '[')) => reader.end_of(from) + 1,
            _ => from + 1,
        }
    }

    /// The piece after the next comma of a bracket.
    pub(super) fn next(reader: &Reader<'a>, open: usize, from: usize) -> usize {
        let end = reader.end_of(open);
        let comma = (from..end).find(|at| {
            reader.around(*at) == Some(open) && reader.token(*at).is_some_and(|one| one.is(','))
        });
        comma.map_or(end, |comma| comma + 1)
    }

    pub(super) fn read(&self, from: usize, path: &[Step<'a>], found: &mut Vec<Own<'a>>) {
        let Some(token) = self.reader.token(from) else {
            return;
        };
        match token.shape() {
            Shape::Word => found.push(Own {
                name: token.text(),
                scope: self.scope.clone(),
                source: self.source.clone(),
                path: path.to_vec(),
            }),
            Shape::Sign(sign @ ('{' | '[')) => {
                let end = self.reader.end_of(from);
                let mut at = from + 1;
                for place in 0.. {
                    if at >= end {
                        return;
                    }
                    let one = self.reader.token(at);
                    let (step, inner) = self.part(sign, place, at, one);
                    let deeper = [path, &step].concat();
                    self.read(inner, &deeper, found);
                    at = Self::next(self.reader, from, at);
                }
            }
            _ => {}
        }
    }

    /// The step to one part of a pattern, and where its own pattern starts.
    fn part(
        &self,
        sign: char,
        place: usize,
        at: usize,
        one: Option<Token<'a>>,
    ) -> (Vec<Step<'a>>, usize) {
        if sign == '[' {
            return (vec![Step::Place(place)], at);
        }
        let Some(name) = one.filter(|one| one.shape() == Shape::Word) else {
            // `...rest` holds what is left.
            return (Vec::new(), at + 1);
        };
        let renamed = self.reader.token(at + 1).is_some_and(|colon| colon.is(':'));
        let inner = if renamed { at + 2 } else { at };
        (vec![Step::Member(name.text())], inner)
    }
}
