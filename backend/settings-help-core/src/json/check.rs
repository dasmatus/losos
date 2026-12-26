//! What is wrong in a JSON file. `serde_json` decides whether it is JSON; the
//! walk here finds the place and the words for the first mistake.

use alloc::{collections::BTreeSet, vec, vec::Vec};
use core::ops::Range;

use losos_editor_core::{Flaw, Place};
use serde::de::IgnoredAny;

use super::{
    outline::Outline,
    slip::Slip,
    token::{Sign, Token},
};

/// What may come next.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Next {
    Value,
    /// A value, or the end of an empty list.
    ValueOrEnd,
    Name,
    /// A name, or the end of an empty object.
    NameOrEnd,
    Colon,
    CommaOrEnd,
}

#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(new)]
pub(super) struct Check<'a> {
    text: &'a str,
}

impl Check<'_> {
    pub(super) fn flaws(self) -> Vec<Flaw> {
        if self.text.trim().is_empty() {
            return Vec::new();
        }
        let Err(why) = serde_json::from_str::<IgnoredAny>(self.text) else {
            return self.repeated();
        };
        let (range, slip) = self.first().unwrap_or_else(|| {
            let end = Place::new(self.text).letter(why.line(), why.column());
            (end.saturating_sub(1)..end, Slip::Syntax)
        });
        vec![Flaw::refused(self.units(&range), slip.key(), Vec::new())]
    }

    fn units(self, range: &Range<usize>) -> Range<usize> {
        Place::new(self.text).range(range.start, range.end)
    }

    /// A reader keeps the last of two fields with one name.
    fn repeated(self) -> Vec<Flaw> {
        let outline = Outline::read(self.text);
        let mut met = BTreeSet::new();
        let twice = outline
            .fields()
            .iter()
            .filter(|field| !met.insert((field.object(), field.name().as_str())));
        twice
            .map(|field| {
                let hole = vec![("name", field.name().clone())];
                Flaw::warning(self.units(field.name_range()), Slip::Twice.key(), hole)
            })
            .collect()
    }

    fn first(self) -> Option<(Range<usize>, Slip)> {
        let mut open: Vec<Token> = Vec::new();
        let mut next = Next::Value;
        let mut last: Option<Token> = None;
        for token in Token::all(self.text) {
            let before = last.as_ref();
            if before.is_some() && open.is_empty() {
                return Some((token.range().clone(), Slip::After));
            }
            match self.step(&token, next, &mut open) {
                Ok(then) => next = then,
                Err(slip) => {
                    let earlier = matches!(slip, Slip::Comma | Slip::Colon | Slip::LastComma);
                    let blamed = before.filter(|_| earlier).unwrap_or(&token);
                    return Some((blamed.range().clone(), slip));
                }
            }
            last = Some(token);
        }
        open.last()
            .map(|bracket| (bracket.range().clone(), Slip::Open))
    }

    fn step(self, token: &Token, next: Next, open: &mut Vec<Token>) -> Result<Next, Slip> {
        let sign = token.sign();
        if sign == Sign::OpenText {
            return Err(Slip::Quote);
        }
        match (next, sign) {
            (Next::Colon, Sign::Colon) => return Ok(Next::Value),
            (Next::Colon, _) => return Err(Slip::Colon),
            (Next::Name | Next::NameOrEnd, Sign::Text) => return Ok(Next::Colon),
            (Next::Name, Sign::Close) | (Next::Value, Sign::ListClose) => {
                return Err(Self::ending(next, open));
            }
            (Next::Name | Next::NameOrEnd, Sign::Word) => return Err(Slip::Name),
            (Next::Name, _) => return Err(Slip::Syntax),
            _ => {}
        }
        if matches!(sign, Sign::Close | Sign::ListClose) {
            return Self::close(sign, next, open);
        }
        match (next, sign) {
            (Next::CommaOrEnd, Sign::Comma) => {
                let object = open.last().is_some_and(|last| last.sign() == Sign::Open);
                Ok(if object { Next::Name } else { Next::Value })
            }
            (Next::CommaOrEnd, _) => Err(Slip::Comma),
            (Next::Value | Next::ValueOrEnd, _) => self.value(token, open),
            _ => Err(Slip::Syntax),
        }
    }

    /// A closing bracket where something is still missing.
    fn ending(next: Next, open: &[Token]) -> Slip {
        let list = open
            .last()
            .is_some_and(|last| last.sign() == Sign::ListOpen);
        match next {
            Next::Name => Slip::LastComma,
            Next::Value if list => Slip::LastComma,
            _ => Slip::Value,
        }
    }

    fn close(sign: Sign, next: Next, open: &mut Vec<Token>) -> Result<Next, Slip> {
        if next == Next::Value {
            return Err(Slip::Value);
        }
        let opener = open.pop().map(|bracket| bracket.sign());
        let fits = matches!(
            (opener, sign),
            (Some(Sign::Open), Sign::Close) | (Some(Sign::ListOpen), Sign::ListClose)
        );
        fits.then_some(Next::CommaOrEnd).ok_or(Slip::Close)
    }

    fn value(self, token: &Token, open: &mut Vec<Token>) -> Result<Next, Slip> {
        match token.sign() {
            Sign::Open => {
                open.push(token.clone());
                Ok(Next::NameOrEnd)
            }
            Sign::ListOpen => {
                open.push(token.clone());
                Ok(Next::ValueOrEnd)
            }
            Sign::Text => Ok(Next::CommaOrEnd),
            Sign::Word => {
                let word = self.text.get(token.range().clone()).unwrap_or_default();
                let known = serde_json::from_str::<IgnoredAny>(word).is_ok();
                known.then_some(Next::CommaOrEnd).ok_or(Slip::Word)
            }
            _ => Err(Slip::Value),
        }
    }
}
