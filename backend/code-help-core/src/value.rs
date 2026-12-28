//! What the values of a script are.

use alloc::{boxed::Box, string::ToString, vec::Vec};
use core::cell::Cell;

use crate::api::Api;
use crate::kind::{Kind, Signature};
use crate::names::Names;
use crate::reader::Reader;
use crate::token::{Shape, Token, Zone};

mod own;
mod start;

/// A script, its names and what the box gives it.
#[derive(Debug, losos_fields::Fields)]
#[fields(get(reader, names, api))]
pub(crate) struct Script<'a> {
    reader: Reader<'a>,
    names: Names<'a>,
    api: Api,
    /// How many values may still be looked at for the question asked: names
    /// that stand for one another could go on for very long.
    left: Cell<u32>,
}

impl<'a> Script<'a> {
    pub(crate) fn new(reader: Reader<'a>, api: Api) -> Script<'a> {
        let names = Names::of(&reader);
        Script {
            reader,
            names,
            api,
            left: Cell::new(0),
        }
    }

    /// Before every question about a place.
    pub(crate) fn begin(&self) {
        self.left.set(4_000);
    }

    /// The kind of the value that ends just before a piece.
    pub(crate) fn before(&self, index: usize) -> Kind {
        let start = index.checked_sub(1).and_then(|last| self.start(last));
        start.map_or(Kind::Any, |start| self.value(start, index, 0).0)
    }

    /// The kind of the value from a piece on, up to `until` at the most, and
    /// the piece after it. `depth` ends a value that is made of itself.
    pub(crate) fn value(&self, from: usize, until: usize, depth: usize) -> (Kind, usize) {
        let left = self.left.get();
        self.left.set(left.saturating_sub(1));
        let goes_on = left > 0 && depth < 24 && from < until;
        let Some(token) = self.reader.token(from).filter(|_| goes_on) else {
            return (Kind::Any, from + 1);
        };
        let next = self.reader.token(from + 1);
        let mut found = match token.shape() {
            Shape::Text { .. } => (Kind::Text, from + 1),
            Shape::Number => (Kind::Number, from + 1),
            Shape::Word if token.is_word("await") => {
                let (kind, end) = self.value(from + 1, until, depth + 1);
                return match kind {
                    Kind::Promise(inner) => (*inner, end),
                    other => (other, end),
                };
            }
            Shape::Word if token.is_word("new") => {
                (Api::made(next.map_or("", |class| class.text())), from + 2)
            }
            Shape::Word if matches!(token.text(), "true" | "false") => (Kind::Truth, from + 1),
            Shape::Word if next.is_some_and(|next| next.shape() == Shape::Arrow) => {
                return (Kind::Any, from + 1);
            }
            Shape::Word => (self.name(token.text(), from, depth), from + 1),
            Shape::Sign('(') => {
                let end = self.reader.end_of(from) + 1;
                let next = self.reader.token(end);
                if next.is_some_and(|next| next.shape() == Shape::Arrow) {
                    return (Kind::Any, end);
                }
                (self.value(from + 1, until, depth + 1).0, end)
            }
            Shape::Sign('[') => {
                let item = self.value(from + 1, self.reader.end_of(from), depth + 1).0;
                (Kind::List(Box::new(item)), self.reader.end_of(from) + 1)
            }
            Shape::Sign('{') => (self.object(from, depth), self.reader.end_of(from) + 1),
            _ => return (Kind::Any, from + 1),
        };
        // `new Date()` is made already.
        if token.is_word("new") && self.is_at('(', found.1) {
            found.1 = self.reader.end_of(found.1) + 1;
        }
        self.follow(found, until, depth)
    }

    pub(crate) fn is_at(&self, sign: char, index: usize) -> bool {
        self.reader.token(index).is_some_and(|token| token.is(sign))
    }

    /// The members, calls and places written after a value.
    fn follow(&self, found: (Kind, usize), until: usize, depth: usize) -> (Kind, usize) {
        let (mut kind, mut at) = found;
        while at < until {
            let Some(token) = self.reader.token(at) else {
                break;
            };
            match token.shape() {
                Shape::Sign('.') if at + 1 < until => {
                    let name = self.reader.token(at + 1).map_or("", |name| name.text());
                    kind = self.member(&kind, name);
                    at += 2;
                }
                Shape::Sign('(') if token.zone() == Zone::Code => {
                    kind = match kind {
                        Kind::Function(signature) => self.given(&signature, at, depth),
                        _ => Kind::Any,
                    };
                    at = self.reader.end_of(at) + 1;
                }
                Shape::Sign('[') => {
                    kind = match kind {
                        Kind::List(item) => *item,
                        _ => Kind::Any,
                    };
                    at = self.reader.end_of(at) + 1;
                }
                // What an operator makes of it is not followed.
                Shape::Sign('+' | '-' | '*' | '/' | '%' | '<' | '>' | '&' | '=' | '!') => {
                    return (Kind::Any, at)
                }
                _ => break,
            }
        }
        (kind, at)
    }

    pub(crate) fn member(&self, kind: &Kind, name: &str) -> Kind {
        let found = self.api.member(kind, name);
        if let Some(found) = found {
            return found.kind().clone();
        }
        // An entry of a collection has the fields the app adds to it.
        let entry = matches!(kind, Kind::Named(kind) if kind == "Entry");
        let fields = if entry {
            self.entry_fields()
        } else {
            Vec::new()
        };
        let mut fields = fields.into_iter();
        let field = fields.find(|(field, _)| field == name);
        field.map_or(Kind::Any, |(_, kind)| kind)
    }

    /// What a call gives.
    fn given(&self, signature: &Signature, open: usize, depth: usize) -> Kind {
        let known = |kind: &Kind| {
            let Kind::Argument(name) = kind else {
                return None;
            };
            let place = signature
                .takes()
                .iter()
                .position(|takes| takes.name() == name)?;
            let from = self.argument(open, place)?;
            let written = self.reader.token(from).filter(Token::is_text);
            let reading = written.map(|token| token.inside());
            if let Some(reading) = reading.filter(|name| self.api.lists(name)) {
                return Some(Kind::Named(reading.to_string()));
            }
            Some(self.value(from, self.reader.end_of(open), depth + 1).0)
        };
        signature.gives().clone().with(&known)
    }

    /// Where an argument of a call starts.
    pub(crate) fn argument(&self, open: usize, place: usize) -> Option<usize> {
        let mut inside = open + 1..self.reader.end_of(open);
        inside.find(|at| {
            self.reader.around(*at) == Some(open)
                && self.reader.part(open, *at) == place
                && !self.is_at(',', *at)
        })
    }
}
