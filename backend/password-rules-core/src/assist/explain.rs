//! What a word means, what a call wants, which rules there are and what a
//! flaw is about.

use alloc::{format, string::ToString, vec::Vec};
use core::ops::Range;

use losos_editor_core::{Call, Hover, Part};

use super::dictionary::Word;
use super::names::Names;
use super::reader::Shape;
use super::Assist;

impl Assist<'_> {
    /// What the word at an offset is, where it is one of the language or a
    /// name of the script.
    #[must_use]
    pub fn hover(&self, units: usize) -> Option<Hover> {
        let at = self.place.byte(units);
        let index = self.reader.tokens().iter().position(|token| {
            token.shape() == Shape::Word && token.from() <= at && at <= token.to()
        })?;
        let token = self.reader.token(index)?;
        let range = self.place.range(token.from(), token.to());
        let method = self.reader.follows_dot(index);
        let names = Names::at(&self.reader, index);
        if let Some(name) = names.find(token.text()).filter(|_| !method) {
            let shape = format!("{}: {}", name.text(), name.kind().name());
            return Some(Hover::new(range, shape, None));
        }
        let word = Word::named(token.text(), method)?;
        Some(Hover::new(range, word.shape(), Some(word.about())))
    }

    /// The call an offset is inside the brackets of.
    #[must_use]
    pub fn call(&self, units: usize) -> Option<Call> {
        let mut index = self.reader.before(self.place.byte(units));
        let mut argument = 0;
        loop {
            index = index.checked_sub(1)?;
            match self.reader.token(index)?.shape() {
                Shape::Sign(')' | ']' | '}') => index = self.reader.opening(index)?,
                Shape::Sign(',') => argument += 1,
                Shape::Sign('{' | ';') => return None,
                // The commas of a list are not the call's.
                Shape::Sign('[') => argument = 0,
                Shape::Sign('(') => {
                    let Some(word) = self.reader.called(index) else {
                        argument = 0;
                        continue;
                    };
                    let name = self.reader.token(index - 1)?;
                    let last = word.takes().len().checked_sub(1)?;
                    let at = self.place.units(name.from());
                    return Some(
                        Call::build()
                            .at(at)
                            .name(word.name().to_string())
                            .takes(word.takes().iter().map(ToString::to_string).collect())
                            .gives(word.gives().name().to_string())
                            .argument(argument.min(last))
                            .about(Some(word.about()))
                            .done(),
                    );
                }
                _ => {}
            }
        }
    }

    /// The rules of the script in the order they stand.
    #[must_use]
    pub fn sentences(&self) -> Vec<Part> {
        let tokens = self.reader.tokens();
        let starts = tokens.windows(2).enumerate();
        starts
            .filter_map(|(index, pair)| {
                let [rule, says] = pair else { return None };
                if !rule.is_word("rule") || !matches!(says.shape(), Shape::Text(_)) {
                    return None;
                }
                let end = (index + 2..tokens.len())
                    .find(|close| {
                        tokens.get(*close).is_some_and(|token| token.is('}'))
                            && self.reader.opening(*close) == Some(index + 2)
                    })
                    .and_then(|close| tokens.get(close))
                    .unwrap_or(says);
                let text = says.text().trim_matches(['"', '`']).to_string();
                Some(Part::new(text, self.place.range(rule.from(), end.to())))
            })
            .collect()
    }

    /// The word or sign a flaw is about, from its line and column: never
    /// empty where the script holds anything before it.
    #[must_use]
    pub fn mark(&self, line: usize, column: usize) -> Range<usize> {
        let at = self.place.letter(line, column);
        let tokens = self.reader.tokens();
        let hit = tokens
            .iter()
            .find(|token| token.from() <= at && at < token.to());
        let near = hit.or_else(|| tokens.iter().rev().find(|token| token.to() <= at));
        near.map_or_else(
            || self.place.range(at, at),
            |token| self.place.range(token.from(), token.to()),
        )
    }
}
