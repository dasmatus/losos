//! Where a value starts, what is wanted at a place, and the objects a script
//! writes.

use alloc::{
    string::{String, ToString},
    vec::Vec,
};

use super::Script;
use crate::kind::{Kind, Signature};
use crate::token::{Shape, Zone};

impl Script<'_> {
    /// The first piece of the value a piece ends.
    pub(super) fn start(&self, last: usize) -> Option<usize> {
        let mut at = last;
        loop {
            let token = self.reader.token(at)?;
            let bracket = matches!(token.shape(), Shape::Sign(')' | ']'));
            let first = match token.shape() {
                _ if bracket => self.reader.half(at)?,
                Shape::Word | Shape::Text { .. } => at,
                _ => return None,
            };
            let before = first.checked_sub(1);
            let Some(before) = before.and_then(|before| self.reader.token(before)) else {
                return Some(first);
            };
            // A call or a place of a list goes on to the left, a member's
            // name does past its dot.
            let goes_on = before.zone() == Zone::Code && before.ends_value() && !before.is('}');
            if bracket && goes_on {
                at = first - 1;
            } else if !bracket && before.is('.') {
                at = first.checked_sub(2)?;
            } else {
                return Some(first - usize::from(before.is_word("new")));
            }
        }
    }

    /// The call a bracket belongs to, with the piece its name is.
    pub(crate) fn called(&self, open: usize) -> Option<(Signature, usize)> {
        if !self.reader.token(open)?.is('(') {
            return None;
        }
        let name = open.checked_sub(1)?;
        if self.reader.token(name)?.shape() != Shape::Word {
            return None;
        }
        match self.before(open) {
            Kind::Function(signature) => Some((*signature, name)),
            _ => None,
        }
    }

    /// What is wanted of the value that starts at a piece: by the call it is
    /// an argument of, or by the prop it is given to.
    pub(crate) fn wanted(&self, index: usize) -> Kind {
        let Some(open) = self.reader.around_new(index) else {
            return Kind::Any;
        };
        let around = self.reader.token(open);
        if around.is_some_and(|token| token.is('{') && token.zone() == Zone::Tag) {
            return self.prop_before(open);
        }
        let Some((signature, _)) = self.called(open) else {
            return Kind::Any;
        };
        let takes = signature.takes().get(self.reader.part(open, index));
        takes.map_or(Kind::Any, |takes| takes.kind().clone())
    }

    /// The kind of the prop whose value starts at a piece, after its `=`.
    pub(crate) fn prop_before(&self, index: usize) -> Kind {
        let prop = index
            .checked_sub(2)
            .filter(|_| self.is_at('=', index - 1))
            .and_then(|prop| self.reader.token(prop));
        let props = self
            .tag_name(index)
            .and_then(|name| self.api.props(&name))
            .unwrap_or_default();
        let found = prop.and_then(|prop| props.iter().find(|one| one.name() == prop.text()));
        found.map_or(Kind::Any, |prop| prop.kind().clone())
    }

    /// What a text that starts at a piece may say.
    pub(crate) fn text_wants(&self, index: usize) -> Kind {
        let zone = self.reader.token(index).map(|token| token.zone());
        if zone == Some(Zone::Tag) {
            return self.prop_before(index);
        }
        let Some(before) = index.checked_sub(1) else {
            return Kind::Any;
        };
        let compares = |at: usize| self.is_at('=', at) || self.is_at('!', at);
        let open = self.reader.around_new(index);
        let of_prop = open.and_then(|open| self.reader.token(open));
        let of_prop = of_prop.is_some_and(|open| open.is('{') && open.zone() == Zone::Tag);
        let picked = self.is_at('?', before) || self.is_at(':', before);
        let alone = self.reader.token(index + 1).is_none_or(|next| {
            matches!(next.shape(), Shape::Sign(')' | ',')) || next.shape() == Shape::Word
        });
        if self.is_at('=', before) && before > 0 && compares(before - 1) {
            let mut first = before;
            while first > 0 && compares(first - 1) {
                first -= 1;
            }
            return self.before(first);
        }
        if of_prop && (picked || self.is_at('{', before)) {
            return self.wanted(index);
        }
        let argument = self.is_at('(', before) || self.is_at(',', before);
        if argument && alone && !of_prop {
            return self.wanted(index);
        }
        Kind::Any
    }

    /// The name of the tag a piece is written in.
    pub(crate) fn tag_name(&self, index: usize) -> Option<String> {
        let mut at = index;
        loop {
            at = at.checked_sub(1)?;
            let token = self.reader.token(at)?;
            if token.is('}') {
                at = self.reader.half(at)?;
            } else if token.zone() == Zone::Tag && token.is('<') {
                let name = self.reader.token(at + 1)?;
                return Some(name.text().to_string());
            } else if token.zone() != Zone::Tag || token.is('>') {
                return None;
            }
        }
    }

    /// An object the script writes, as its fields.
    pub(crate) fn object(&self, open: usize, depth: usize) -> Kind {
        let end = self.reader.end_of(open);
        let mut fields: Vec<(String, Kind)> = Vec::new();
        for at in open + 1..end {
            let Some(name) = self.key(open, at) else {
                continue;
            };
            // `{ text }` is short for `{ text: text }`.
            let value = if self.is_at(':', at + 1) { at + 2 } else { at };
            let kind = self.value(value, end, depth + 1).0;
            fields.retain(|(field, _)| *field != name);
            fields.push((name, kind));
        }
        Kind::Object(fields)
    }

    /// The name of the field at a piece, if one starts there.
    pub(crate) fn key(&self, open: usize, at: usize) -> Option<String> {
        let token = self.reader.token(at)?;
        let starts = at == open + 1 || self.is_at(',', at - 1);
        let named = matches!(token.shape(), Shape::Word | Shape::Text { .. });
        let inside = self.reader.around(at) == Some(open);
        (starts && named && inside).then(|| match token.shape() {
            Shape::Word => token.text().to_string(),
            _ => token.inside().to_string(),
        })
    }

    /// The fields the script gives the entries it adds to a collection.
    pub(crate) fn entry_fields(&self) -> Vec<(String, Kind)> {
        let tokens = self.reader.tokens();
        let mut found: Vec<(String, Kind)> = Vec::new();
        for (at, token) in tokens.iter().enumerate() {
            let adds = token.is_word("add") && self.is_at('.', at.wrapping_sub(1));
            if !adds || !self.is_at('(', at + 1) || !self.is_at('{', at + 2) {
                continue;
            }
            if let Kind::Object(fields) = self.object(at + 2, 12) {
                let new = |(name, _): &(String, Kind)| !found.iter().any(|(old, _)| old == name);
                let fields: Vec<_> = fields.into_iter().filter(new).collect();
                found.extend(fields);
            }
        }
        found
    }
}
