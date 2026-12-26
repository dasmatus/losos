//! Which bracket belongs to which.

use alloc::{vec, vec::Vec};

use super::Reader;
use crate::token::Shape;

impl Reader<'_> {
    pub(super) fn match_brackets(&mut self) {
        let count = self.tokens.len();
        let (mut around, mut halves) = (vec![None; count], vec![None; count]);
        let mut open: Vec<(char, usize)> = Vec::new();
        for (index, token) in self.tokens.iter().enumerate() {
            let sign = match token.shape() {
                Shape::Sign(sign) => sign,
                _ => ' ',
            };
            let opens = match sign {
                ')' => '(',
                ']' => '[',
                '}' => '{',
                _ => ' ',
            };
            // A bracket left open inside another ends with it.
            if let Some(place) = open.iter().rposition(|(sign, _)| *sign == opens) {
                let at = open[place].1;
                open.truncate(place);
                halves[at] = Some(index);
                halves[index] = Some(at);
            }
            around[index] = open.last().map(|(_, at)| *at);
            if matches!(sign, '(' | '[' | '{') {
                open.push((sign, index));
            }
        }
        self.around = around;
        self.halves = halves;
    }

    /// The bracket around a piece.
    pub(crate) fn around(&self, index: usize) -> Option<usize> {
        self.around.get(index).copied().flatten()
    }

    /// The bracket around what would be written before a piece.
    pub(crate) fn around_new(&self, index: usize) -> Option<usize> {
        let last = index.checked_sub(1)?;
        if matches!(self.token(last)?.shape(), Shape::Sign('(' | '[' | '{')) {
            Some(last)
        } else {
            self.around(last)
        }
    }

    /// The other half of a bracket.
    pub(crate) fn half(&self, index: usize) -> Option<usize> {
        self.halves.get(index).copied().flatten()
    }

    /// Where a bracket ends: its other half, or the end of the text.
    pub(crate) fn end_of(&self, open: usize) -> usize {
        self.half(open).unwrap_or(self.tokens.len())
    }

    /// Which part between commas of a bracket a piece belongs to.
    pub(crate) fn part(&self, open: usize, index: usize) -> usize {
        let inside = (open + 1..index).filter(|at| self.around(*at) == Some(open));
        inside
            .filter(|at| self.token(*at).is_some_and(|token| token.is(',')))
            .count()
    }
}
