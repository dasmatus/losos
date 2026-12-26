//! What lososd would refuse in an `overrides.nix`, each at its place.

use alloc::{collections::BTreeSet, string::ToString, vec, vec::Vec};
use core::ops::Range;

use losos_editor_core::{Flaw, Place};
use losos_state_core::{
    options::{Alias, OptionsDoc},
    overrides::{Body, Retired},
};

use super::{
    fit::{Kind, Why},
    slip::Slip,
    statement::{File, Statement},
    token::Sign,
};

#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(new)]
pub(super) struct Check<'a> {
    options: &'a OptionsDoc,
    text: &'a str,
}

impl Check<'_> {
    pub(super) fn flaws(self) -> Vec<Flaw> {
        let file = File::read(self.text);
        let mut seen = BTreeSet::new();
        let mut flaws: Vec<Flaw> = file
            .strays()
            .iter()
            .map(|stray| self.flaw(stray, (Slip::Statement.key(), Vec::new())))
            .collect();
        for statement in file.statements() {
            let twice = statement
                .name(self.text)
                .is_some_and(|name| !seen.insert(Alias::canonical(name)));
            if let Some((range, why)) = self.wrong(statement, twice) {
                flaws.push(self.flaw(&range, why));
            }
        }
        if flaws.is_empty() {
            flaws.extend(self.whole());
        }
        flaws
    }

    fn flaw(self, range: &Range<usize>, (key, holes): Why) -> Flaw {
        let range = Place::new(self.text).range(range.start, range.end);
        Flaw::refused(range, key, holes)
    }

    /// The first thing wrong with one setting.
    fn wrong(self, statement: &Statement, twice: bool) -> Option<(Range<usize>, Why)> {
        let at = |range: Range<usize>, slip: Slip| Some((range, (slip.key(), Vec::new())));
        let key = statement.key().clone();
        let Some(name) = statement.name(self.text) else {
            return at(key, Slip::Statement);
        };
        if let Some(why) = self.refuses_name(name) {
            return Some((key, why));
        }
        if twice {
            return at(key, Slip::Twice);
        }
        if statement.equals().is_none() {
            return at(key, Slip::Equals);
        }
        let Some(value) = statement.value_range() else {
            return at(key, Slip::Value);
        };
        let mut signs = statement.value().iter();
        if let Some(open) = signs.find(|token| token.sign() == Sign::OpenText) {
            return at(open.range().clone(), Slip::Quote);
        }
        let raw = self.text.get(value.clone()).unwrap_or_default();
        if raw.contains('\n') {
            return at(value, Slip::Lines);
        }
        let option = self.options.find(Alias::canonical(name));
        let refused = option.and_then(|option| Kind::new(option.editor()).refuses(raw));
        if let Some(why) = refused {
            return Some((value, why));
        }
        let last = statement.value().last()?.range().clone();
        (!statement.ended()).then_some((last, (Slip::Semicolon.key(), Vec::new())))
    }

    fn refuses_name(self, name: &str) -> Option<Why> {
        if Retired::holds(name) {
            return None;
        }
        let hole = vec![("name", alloc::format!("losos.{name}"))];
        let Some(option) = self.options.find(Alias::canonical(name)) else {
            return Some((Slip::Unknown.key(), hole));
        };
        option
            .fixed()
            .is_some()
            .then(|| (Slip::Fixed.key(), Vec::new()))
    }

    /// What only the gate itself sees, told over the first line of the text.
    fn whole(self) -> Option<Flaw> {
        let first = self.text.trim_start();
        let start = self.text.len() - first.len();
        let line = first.lines().next().unwrap_or_default().len();
        let range = start..start + line;
        if let Err(shape) = Body::new(self.text).check_shape() {
            return Some(self.flaw(&range, (Slip::of(shape).key(), Vec::new())));
        }
        let refused = self.options.check_body(self.text).err()?;
        let range = Place::new(self.text).range(range.start, range.end);
        Some(Flaw::error(range, &refused.to_string()))
    }
}
