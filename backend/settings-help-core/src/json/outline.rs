//! Every field of a file, with where it stands and what it holds.

use alloc::{string::String, vec::Vec};
use core::ops::Range;

use super::{
    reader::{Reader, Role},
    token::{Sign, Token},
};

#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(path, name, name_range), copy(object, end), build)]
pub(super) struct Field {
    /// The way to its object.
    path: String,
    /// Which object of the file it is in.
    object: usize,
    name: String,
    name_range: Range<usize>,
    /// Where the last word of it ends.
    end: usize,
}

/// A value that is one word, and the way to it.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, new)]
pub(super) struct Plain {
    path: String,
    /// As the file spells it, quotes included.
    raw: String,
    range: Range<usize>,
}

#[derive(Debug, Default, losos_fields::Fields)]
#[fields(get)]
pub(super) struct Outline {
    fields: Vec<Field>,
    values: Vec<Plain>,
}

impl Outline {
    pub(super) fn read(text: &str) -> Outline {
        let mut outline = Outline::default();
        let mut reader = Reader::default();
        for token in Token::all(text) {
            outline.note(&reader, &token, text);
            reader.take(&token, text);
            if let Some(level) = reader.level().filter(|_| token.sign() != Sign::Comma) {
                outline.reach(level.number(), token.range().end);
            }
        }
        outline
    }

    /// The last field of an object goes on to here.
    fn reach(&mut self, object: usize, end: usize) {
        let mut fields = self.fields.iter_mut().rev();
        if let Some(field) = fields.find(|field| field.object == object) {
            field.end = end;
        }
    }

    fn note(&mut self, reader: &Reader, token: &Token, text: &str) {
        let raw = text.get(token.range().clone()).unwrap_or_default();
        let level = reader.level();
        if !token.is_plain() {
            return;
        }
        if reader.role() == Role::Value {
            let range = token.range().clone();
            self.values
                .push(Plain::new(reader.value_path(), raw.into(), range));
        } else if let Some(level) = level.filter(|_| token.sign() != Sign::Word) {
            let field = Field::build()
                .path(level.path().clone())
                .object(level.number())
                .name(text.get(token.inside()).unwrap_or_default().into())
                .name_range(token.range().clone())
                .end(token.range().end);
            self.fields.push(field.done());
        }
    }
}
