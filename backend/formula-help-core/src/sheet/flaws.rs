//! What is wrong with a formula, where it is.

use alloc::{
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};

use losos_editor_core::{Flaw, Language, Severity};
use losos_sheets_core::Formula;

use super::{call::Bracket, order::Order, Function, Shape, Sheet, Table, Token};

type Holes = Vec<(&'static str, String)>;

impl Sheet {
    pub(super) fn found(&self) -> Vec<Flaw> {
        let text = self.text.trim();
        if text.is_empty() || text == "=" {
            return Vec::new();
        }
        if !text.starts_with('=') {
            let whole = self.place().range(0, self.text.len());
            return vec![Flaw::refused(whole, "formulaHelp.flaw.start", Vec::new())];
        }
        let tokens = self.tokens();
        let mut flaws = Vec::new();
        for index in 0..tokens.len() {
            flaws.extend(self.at_token(&tokens, index));
        }
        flaws.extend(self.brackets(&tokens));
        let refused = flaws.iter().any(|flaw| flaw.severity() == Severity::Error);
        if !refused && Formula::parse(text).is_err() {
            // What is left is how the pieces are put together.
            let odd = Order::misplaced(&tokens).or(tokens.last());
            flaws.extend(odd.map(|token| self.refused(token, "whole", Vec::new())));
        }
        flaws
    }

    fn refused(&self, token: &Token<'_>, flaw: &str, holes: Holes) -> Flaw {
        let range = self.place().range(token.from(), token.to());
        Flaw::refused(range, &format!("formulaHelp.flaw.{flaw}"), holes)
    }

    fn at_token(&self, tokens: &[Token<'_>], index: usize) -> Option<Flaw> {
        let token = &tokens[index];
        let name = |name: &str| vec![("name", name.to_string())];
        match token.shape() {
            Shape::Unknown => Some(self.refused(token, "letter", name(token.text()))),
            Shape::Text { closed: false } => Some(self.refused(token, "quote", Vec::new())),
            Shape::Colon => self.range_at(tokens, index),
            Shape::Name if token.is_word(&["AND", "OR", "NOT", "TRUE", "FALSE"]) => None,
            Shape::Name => match tokens.get(index + 1) {
                Some(next) if next.shape() == Shape::Open => match Function::named(token.text()) {
                    Some(function) => self.arguments_at(tokens, index, function),
                    None => Some(self.refused(token, "function", name(token.text()))),
                },
                _ => self.column_at(token),
            },
            _ => None,
        }
    }

    fn column_at(&self, token: &Token<'_>) -> Option<Flaw> {
        let (name, row) = Table::split(token.text());
        let flaw = match self.table.named(name) {
            _ if row == Some(0) => return Some(self.refused(token, "row", Vec::new())),
            Some(column) if column.formulas() => "formulas",
            Some(_) => return None,
            None => "column",
        };
        let holes = vec![("name", name.to_string())];
        if !name.is_ascii() {
            return Some(self.refused(token, flaw, holes));
        }
        let range = self.place().range(token.from(), token.to());
        Some(Flaw::warning(
            range,
            &format!("formulaHelp.flaw.{flaw}"),
            holes,
        ))
    }

    /// A call with too few or too many arguments.
    fn arguments_at(&self, tokens: &[Token<'_>], index: usize, function: Function) -> Option<Flaw> {
        let given = Sheet::arguments(&tokens[index + 1..])?;
        let (fewest, most) = function.count();
        let holes = vec![("shape", function.shape())];
        let fits = (fewest..=most).contains(&given);
        (!fits).then(|| self.refused(&tokens[index], "arguments", holes))
    }

    /// How many arguments stand in the brackets that open here, or nothing
    /// while they are not closed.
    fn arguments(tokens: &[Token<'_>]) -> Option<usize> {
        let mut depth = 0_usize;
        let mut commas = 0;
        for (index, token) in tokens.iter().enumerate() {
            match token.shape() {
                Shape::Open => depth += 1,
                Shape::Comma if depth == 1 => commas += 1,
                Shape::Close if depth == 1 => return Some(if index == 1 { 0 } else { commas + 1 }),
                Shape::Close => depth = depth.saturating_sub(1),
                _ => {}
            }
        }
        None
    }

    /// A range runs down one column, inside a function that takes one.
    fn range_at(&self, tokens: &[Token<'_>], colon: usize) -> Option<Flaw> {
        let cell = |index: usize| {
            let token = tokens
                .get(index)
                .filter(|token| token.shape() == Shape::Name)?;
            let (name, row) = Table::split(token.text());
            Some((name, row?))
        };
        let ends = colon.checked_sub(1).and_then(cell).zip(cell(colon + 1));
        let down = |((from, first), (to, last)): ((&str, usize), (&str, usize))| {
            from == to && first <= last
        };
        if !ends.is_some_and(down) {
            return Some(self.refused(&tokens[colon], "range", Vec::new()));
        }
        let bracket = Bracket::open(&tokens[..colon - 1]).pop();
        let whole = bracket.filter(Bracket::fresh);
        let taken = whole
            .and_then(Bracket::function)
            .is_some_and(Function::takes_range);
        (!taken).then(|| self.refused(&tokens[colon], "place", Vec::new()))
    }

    /// Brackets with no other half.
    fn brackets(&self, tokens: &[Token<'_>]) -> Vec<Flaw> {
        let mut open = Vec::new();
        let mut alone = Vec::new();
        for token in tokens {
            match token.shape() {
                Shape::Open => open.push(token),
                Shape::Close if open.pop().is_none() => alone.push(token),
                _ => {}
            }
        }
        let alone = open.into_iter().chain(alone);
        alone
            .map(|token| self.refused(token, "bracket", Vec::new()))
            .collect()
    }
}
