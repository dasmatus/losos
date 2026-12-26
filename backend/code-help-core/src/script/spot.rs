//! What can stand at a place of a script.

use alloc::string::{String, ToString};

use super::ScriptHelp;
use crate::kind::Kind;
use crate::token::{Shape, Token, Zone};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Spot {
    /// A member of a value.
    Member(Kind),
    /// A field of an object an option is made of, or of one taken apart.
    Field {
        of: Kind,
        written: bool,
    },
    /// Where a statement starts.
    Statement,
    Value,
    /// After `<`.
    Component,
    Prop {
        of: String,
    },
}

impl ScriptHelp<'_> {
    /// What fits where the piece `index` is, or would be, which starts at
    /// the byte `from`.
    pub(super) fn spot(&self, index: usize, from: usize) -> Option<Spot> {
        let reader = self.script.reader();
        let Some(before) = index.checked_sub(1) else {
            return Some(Spot::Statement);
        };
        let last = reader.token(before)?;
        match reader.zone_at(from) {
            Zone::Template | Zone::Prose => return None,
            Zone::Tag => return self.tag_spot(index, last, from),
            Zone::Code => {}
        }
        if last.is('.') {
            return Some(Spot::Member(self.script.before(before)));
        }
        if let Some(field) = self.field(index) {
            return Some(field);
        }
        if self.is_new_name(index, last) {
            return None;
        }
        let new_line = reader
            .text()
            .get(last.to()..from)
            .is_some_and(|between| between.contains('\n'));
        let prop = last.is('{') && last.zone() == Zone::Tag;
        match last.shape() {
            Shape::Sign('{') if prop => Some(Spot::Value),
            Shape::Sign(';' | '{' | '}') => Some(Spot::Statement),
            _ if last.ends_value() => new_line.then_some(Spot::Statement),
            _ => Some(Spot::Value),
        }
    }

    fn tag_spot(&self, index: usize, last: Token<'_>, from: usize) -> Option<Spot> {
        if last.is('<') {
            return Some(Spot::Component);
        }
        // A prop starts after a space, not at the end of what is before.
        if last.is('=') || last.is('/') || last.to() == from {
            return None;
        }
        Some(Spot::Prop {
            of: self.script.tag_name(index)?,
        })
    }

    /// Fields, where an object with known ones is written or taken apart.
    fn field(&self, index: usize) -> Option<Spot> {
        let script = &self.script;
        let open = script.reader().around_new(index)?;
        let starts = index == open + 1 || script.is_at(',', index - 1);
        if !starts || !script.is_at('{', open) || !script.reader().is_code(open) {
            return None;
        }
        let taken = open
            .checked_sub(1)
            .and_then(|before| script.reader().token(before));
        if taken.is_some_and(|word| matches!(word.text(), "const" | "let" | "var")) {
            let value = script.reader().half(open)? + 2;
            let of = script.value(value, usize::MAX, 0).0;
            return Some(Spot::Field { of, written: false });
        }
        let of = script.wanted(open);
        let known = !script.api().members(&of).is_empty();
        known.then_some(Spot::Field { of, written: true })
    }

    /// Whether a name of the script's own choosing is being written.
    fn is_new_name(&self, index: usize, last: Token<'_>) -> bool {
        let names = ["const", "let", "var", "function", "class"];
        if last.shape() == Shape::Word && names.contains(&last.text()) {
            return true;
        }
        let reader = self.script.reader();
        let Some(open) = reader.around_new(index) else {
            return false;
        };
        let word = |back: usize| {
            let at = open.checked_sub(back)?;
            Some(reader.token(at)?.text().to_string())
        };
        let near = [word(1), word(2)];
        let is = |place: usize, name: &str| near[place].as_deref() == Some(name);
        let arrow = reader.half(open).and_then(|end| reader.token(end + 1));
        let takes = arrow.is_some_and(|token| token.shape() == Shape::Arrow);
        let declares = names.iter().any(|name| is(0, name));
        takes || declares || is(0, "catch") || (self.script.is_at('(', open) && is(1, "function"))
    }
}
