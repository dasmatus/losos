//! The names a script gives with `let`, `const` and `for`, and where each
//! can be used.

use alloc::vec::Vec;

use super::kind::Kind;
use super::reader::{Reader, Shape};

/// A name of the script's own.
#[derive(Debug, Clone, Copy)]
pub(super) struct Name<'a> {
    text: &'a str,
    kind: Kind,
    /// What it holds, where that is a list.
    holds: Kind,
}

impl<'a> Name<'a> {
    pub(super) fn text(&self) -> &'a str {
        self.text
    }

    pub(super) fn kind(&self) -> Kind {
        self.kind
    }

    pub(super) fn holds(&self) -> Kind {
        self.holds
    }
}

/// The names in use, newest last, with the blocks still open around them.
#[derive(Debug, Default)]
pub(super) struct Names<'a> {
    known: Vec<Name<'a>>,
    blocks: Vec<usize>,
    /// Names a `for` gives to the block after it.
    coming: Vec<Name<'a>>,
}

impl<'a> Names<'a> {
    /// The names that can be used after the first `count` tokens.
    pub(super) fn at(reader: &Reader<'a>, count: usize) -> Names<'a> {
        let mut seen = Names::default();
        for index in 0..count {
            let Some(token) = reader.token(index) else {
                break;
            };
            match token.shape() {
                Shape::Sign('{') => {
                    seen.blocks.push(seen.known.len());
                    seen.known.append(&mut seen.coming);
                }
                Shape::Sign('}') => {
                    let kept = seen.blocks.pop().unwrap_or_default();
                    seen.known.truncate(kept);
                }
                Shape::Sign(';') => seen.declare(reader, index),
                Shape::Word if token.text() == "in" => seen.run_over(reader, index, count),
                _ => {}
            }
        }
        seen
    }

    /// A finished `let name = value;` that ends at `end`.
    fn declare(&mut self, reader: &Reader<'a>, end: usize) {
        let start = Self::statement(reader, end);
        let opens = |word| reader.token(start).is_some_and(|token| token.is_word(word));
        let Some(name) = reader.token(start + 1) else {
            return;
        };
        if name.shape() != Shape::Word || !(opens("let") || opens("const")) {
            return;
        }
        let given = start + 3..end;
        self.known.push(Name {
            text: name.text(),
            kind: reader.kind(given.clone(), self),
            holds: reader.holds(given, self),
        });
    }

    /// The first token of the statement that ends before `end`.
    fn statement(reader: &Reader<'a>, end: usize) -> usize {
        let mut index = end;
        while let Some(before) = index.checked_sub(1).and_then(|last| reader.token(last)) {
            match before.shape() {
                Shape::Sign('}' | ')' | ']') => {
                    let Some(open) = reader.opening(index - 1) else {
                        return index;
                    };
                    // The end of a block before this statement, not a map in it.
                    let map = open
                        .checked_sub(1)
                        .and_then(|hash| reader.token(hash))
                        .is_some_and(|hash| hash.is('#'));
                    if before.is('}') && !map && !Self::continues(reader, index) {
                        return index;
                    }
                    index = open;
                }
                Shape::Sign(';' | '{') => return index,
                _ => index -= 1,
            }
        }
        index
    }

    /// Whether the token after a block belongs to the same statement, as the
    /// `;` of `let kind = if … { … };` does.
    fn continues(reader: &Reader<'a>, index: usize) -> bool {
        reader
            .token(index)
            .is_some_and(|next| next.is(';') || next.is_word("else"))
    }

    /// The names of `for name in list {` or `for (name, count) in list {`.
    fn run_over(&mut self, reader: &Reader<'a>, index: usize, count: usize) {
        let Some(start) = (0..index)
            .rev()
            .take(6)
            .find(|at| reader.token(*at).is_some_and(|token| token.is_word("for")))
        else {
            return;
        };
        let end = (index..count)
            .find(|at| reader.token(*at).is_some_and(|token| token.is('{')))
            .unwrap_or(count);
        let holds = reader.holds(index + 1..end, self);
        let names = (start + 1..index)
            .filter_map(|at| reader.token(at))
            .filter(|token| token.shape() == Shape::Word);
        self.coming = names
            .zip([holds, Kind::Number])
            .map(|(token, kind)| Name {
                text: token.text(),
                kind,
                holds: Kind::Any,
            })
            .collect();
    }

    /// The names of the loop whose list is being written are not there yet.
    pub(super) fn all(&self) -> impl Iterator<Item = &Name<'a>> {
        self.known.iter().rev()
    }

    pub(super) fn find(&self, text: &str) -> Option<&Name<'a>> {
        self.all().find(|name| name.text() == text)
    }

    /// How many blocks are open here.
    pub(super) fn depth(&self) -> usize {
        self.blocks.len()
    }
}
