//! What can stand at a place in a formula.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

use losos_editor_core::{Language, Offer, Offers, Sort};

use super::{call::Bracket, column::Column, Function, Shape, Sheet, Table, Token};

/// The word being written, and what stands around it.
struct Spot<'a> {
    from: usize,
    before: Vec<Token<'a>>,
    /// Whether a bracket already follows.
    called: bool,
}

impl Sheet {
    pub(super) fn offered(&self, at: usize) -> Option<Offers> {
        let spot = self.spot(at)?;
        let offers = match spot.before.last().copied() {
            Some(colon) if colon.shape() == Shape::Colon => self.range_end(&spot),
            Some(last) if last.ends_value() => ["AND", "OR"].map(Sheet::word).to_vec(),
            _ => self.values(&spot),
        };
        let range = self.place().range(spot.from, at);
        (!offers.is_empty()).then(|| Offers::new(range, offers))
    }

    /// Nothing inside a text or a number, or before the `=`.
    fn spot(&self, at: usize) -> Option<Spot<'_>> {
        if at < self.start() {
            return None;
        }
        let tokens = self.tokens();
        let from = Sheet::name_at(&tokens, at).map_or(at, |name| tokens[name].from());
        let before: Vec<Token<'_>> = tokens
            .iter()
            .filter(|one| one.from() < from)
            .copied()
            .collect();
        let free = before.last().is_none_or(|last| match last.shape() {
            Shape::Text { closed } => closed && last.to() <= at,
            Shape::Number => last.to() < at,
            _ => true,
        });
        let called = self
            .text
            .get(at..)
            .is_some_and(|rest| rest.starts_with('('));
        free.then_some(Spot {
            from,
            before,
            called,
        })
    }

    /// A range ends in the column it starts in.
    fn range_end(&self, spot: &Spot<'_>) -> Vec<Offer> {
        let start = spot.before.iter().rev().nth(1);
        let Some((name, Some(_))) = start.map(|start| Table::split(start.text())) else {
            return Vec::new();
        };
        let cell = format!("{name}{}", self.table.last());
        [Offer::plain(&cell, Sort::Value)].to_vec()
    }

    /// Where a value is expected: ranges where a function takes one, then
    /// columns, functions, and the columns once more by letter.
    fn values(&self, spot: &Spot<'_>) -> Vec<Offer> {
        let mut offers = Vec::new();
        let bracket = Bracket::open(&spot.before).pop();
        let whole = bracket.filter(Bracket::fresh);
        if whole
            .and_then(Bracket::function)
            .is_some_and(Function::takes_range)
        {
            // The columns there is something to add up in come first.
            for text in [false, true] {
                let columns = self.table.readable();
                let columns = columns.filter(|column| column.text() == text);
                offers.extend(columns.map(|column| self.range(column)));
            }
        }
        let columns = || self.table.readable();
        offers.extend(columns().map(|column| self.column(column, column.written(&self.table))));
        offers.extend(Function::all().map(|function| self.function(function, spot.called)));
        offers.extend(["TRUE", "FALSE", "NOT"].map(Sheet::word));
        let by_name = columns().filter(|column| column.written(&self.table) != column.letter());
        offers.extend(by_name.map(|column| self.column(column, column.letter())));
        offers
    }

    fn word(word: &str) -> Offer {
        let about = Some(format!("formulaHelp.sheet.{word}"));
        let offer = Offer::build().name(word.into()).sort(Sort::Keyword);
        offer
            .shape(word.into())
            .snippet(word.into())
            .about(about)
            .done()
    }

    /// Every row of a column.
    fn range(&self, column: &Column) -> Offer {
        let written = column.written(&self.table);
        let range = format!("{written}1:{written}{}", self.table.last());
        Offer::build()
            .name(range.clone())
            .sort(Sort::Value)
            .shape(range.clone())
            .snippet(range)
            .about(Some("formulaHelp.sheet.range".to_string()))
            .done()
    }

    fn column(&self, column: &Column, written: &str) -> Offer {
        Offer::build()
            .name(written.to_string())
            .sort(Sort::Property)
            .shape(column.shape(written, written))
            .snippet(self.whole(written))
            .about(Some("formulaHelp.sheet.column".to_string()))
            .done()
    }

    fn function(&self, function: Function, called: bool) -> Offer {
        let name = function.name();
        let holes = (1..=function.count().0).map(|hole| format!("${{{hole}}}"));
        let holes: Vec<String> = holes.collect();
        let snippet = if called {
            name.to_string()
        } else {
            format!("{name}({})", holes.join(", "))
        };
        Offer::build()
            .name(name.to_string())
            .sort(Sort::Function)
            .shape(function.shape())
            .snippet(self.whole(&snippet))
            .about(Some(function.about()))
            .done()
    }

    /// The first thing in a cell writes the `=` of the formula too.
    fn whole(&self, written: &str) -> String {
        let begun = self.text.trim_start().starts_with('=');
        format!("{}{written}", if begun { "" } else { "=" })
    }
}
