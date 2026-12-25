//! What can stand at a place in a script.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

use losos_editor_core::{Offer, Offers, Sort};

use super::dictionary::Word;
use super::kind::Kind;
use super::names::Names;
use super::reader::Shape;
use super::Assist;

/// What may stand at a place, told from the words before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Spot {
    /// After the dot of a value.
    Member(Kind),
    /// Where a statement starts: outside every rule, or in how many blocks.
    Statement(usize),
    /// Where a value is wanted.
    Value,
    /// After a value, where only `in` and `else` fit.
    After,
}

impl Assist<'_> {
    /// The suggestions at an offset, or nothing where a text, a comment or a
    /// new name is being written.
    #[must_use]
    pub fn offers(&self, units: usize) -> Option<Offers> {
        let at = self.place.byte(units);
        if self.reader.quiet(at) {
            return None;
        }
        let ended = self.reader.before(at);
        let typed = [Some(ended), ended.checked_sub(1)]
            .into_iter()
            .flatten()
            .find(|index| {
                self.reader
                    .token(*index)
                    .is_some_and(|token| token.from() < at && at <= token.to())
            })
            .and_then(|index| Some((index, self.reader.token(index)?)));
        let (index, from) = match typed {
            Some((_, token)) if token.shape() == Shape::Number => return None,
            Some((index, token)) if token.shape() == Shape::Word => (index, token.from()),
            _ => (ended, at),
        };
        let names = Names::at(&self.reader, index);
        let spot = self.spot(index, &names)?;
        let rest = self.reader.script().get(at..).unwrap_or_default();
        let rest =
            rest.trim_start_matches(|letter: char| letter.is_alphanumeric() || letter == '_');
        let line = rest.split('\n').next().unwrap_or_default().trim_start();
        let offers = Self::own(spot, &names)
            .chain(
                Self::ordered(spot)
                    .into_iter()
                    .map(|word| Self::offer(word, line)),
            )
            .collect();
        Some(Offers::new(self.place.units(from)..units, offers))
    }

    fn spot(&self, index: usize, names: &Names<'_>) -> Option<Spot> {
        let Some(last) = index.checked_sub(1) else {
            return Some(Spot::Statement(0));
        };
        let before = self.reader.token(last)?;
        match before.shape() {
            Shape::Sign('.') if self.reader.follows_dot(index) => {
                let value = last.checked_sub(1)?;
                Some(Spot::Member(self.reader.kind_of(value, names)))
            }
            Shape::Sign('{') if last > 0 && self.reader.token(last - 1)?.is('#') => None,
            Shape::Sign('{' | '}' | ';') => Some(Spot::Statement(names.depth())),
            Shape::Sign(')' | ']') | Shape::Text(_) | Shape::Number => Some(Spot::After),
            Shape::Word => match before.text() {
                "rule" | "let" | "const" | "for" => None,
                "in" | "if" | "while" | "switch" | "else" => Some(Spot::Value),
                _ => Some(Spot::After),
            },
            Shape::Sign('(') if last > 0 && self.reader.token(last - 1)?.is_word("for") => None,
            _ => Some(Spot::Value),
        }
    }

    /// The script's own names, the newest first.
    fn own<'n>(spot: Spot, names: &'n Names<'_>) -> impl Iterator<Item = Offer> + 'n {
        let shown = matches!(spot, Spot::Statement(_) | Spot::Value);
        let mut seen: Vec<&str> = Vec::new();
        names
            .all()
            .filter(move |name| {
                let new = shown && !seen.contains(&name.text());
                seen.push(name.text());
                new
            })
            .map(|name| {
                Offer::build()
                    .name(name.text().to_string())
                    .sort(Sort::Own)
                    .shape(format!("{}: {}", name.text(), name.kind().name()))
                    .snippet(name.text().to_string())
                    .about(None)
                    .done()
            })
    }

    /// The language's words that fit. Outside the rules its keywords come
    /// first, because a new rule is what is most often written there.
    fn ordered(spot: Spot) -> Vec<Word> {
        let mut words: Vec<Word> = Word::all().filter(|word| Self::fits(spot, *word)).collect();
        if spot != Spot::Statement(0) {
            words.sort_by_key(|word| word.sort() == Sort::Keyword);
        }
        words
    }

    fn fits(spot: Spot, word: Word) -> bool {
        match (spot, word.sort()) {
            (Spot::Member(kind), _) => word.fits(kind),
            (Spot::After, _) => word.name() == "in",
            (_, Sort::Method | Sort::Own) => false,
            (Spot::Statement(depth), Sort::Keyword) => match word.name() {
                "rule" => depth == 0,
                "break" | "continue" => depth > 1,
                "in" => false,
                _ => true,
            },
            (Spot::Value, Sort::Keyword) => matches!(word.name(), "if" | "switch"),
            _ => true,
        }
    }

    /// `line` is what already follows on the line: brackets that are there
    /// are not written again.
    fn offer(word: Word, line: &str) -> Offer {
        let alone = match word.sort() {
            Sort::Keyword => !line.is_empty() && !line.starts_with('}'),
            _ => line.starts_with('('),
        };
        let snippet = if alone {
            String::from(word.name())
        } else {
            word.snippet()
        };
        Offer::build()
            .name(word.name().to_string())
            .sort(word.sort())
            .shape(word.shape())
            .snippet(snippet)
            .about(Some(word.about()))
            .done()
    }
}
