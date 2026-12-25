//! What a piece of a script gives, told from its words alone. A guess: what
//! cannot be told is [`Kind::Any`], and an editor then offers everything.

use core::ops::Range;

use super::dictionary::Word;
use super::kind::Kind;
use super::names::Names;
use super::reader::{Reader, Shape};

impl<'a> Reader<'a> {
    /// What the tokens of `range` give together.
    pub(super) fn kind(&self, range: Range<usize>, names: &Names<'a>) -> Kind {
        if self.compares(range.clone()) {
            return Kind::Truth;
        }
        range
            .end
            .checked_sub(1)
            .filter(|last| range.contains(last))
            .map_or(Kind::Any, |last| self.kind_of(last, names))
    }

    /// Whether a comparison or a yes and no stands outside every bracket.
    fn compares(&self, range: Range<usize>) -> bool {
        let mut depth = 0_i32;
        for index in range {
            let Some(token) = self.token(index) else {
                return false;
            };
            match token.shape() {
                Shape::Sign('(' | '[' | '{') => depth += 1,
                Shape::Sign(')' | ']' | '}') => depth -= 1,
                Shape::Sign('=' | '<' | '>' | '&' | '|' | '!') if depth == 0 => return true,
                Shape::Word if depth == 0 && token.text() == "in" => return true,
                _ => {}
            }
        }
        false
    }

    /// What the value that ends with token `last` is.
    pub(super) fn kind_of(&self, last: usize, names: &Names<'a>) -> Kind {
        let Some(token) = self.token(last) else {
            return Kind::Any;
        };
        match token.shape() {
            Shape::Text(_) => Kind::Text,
            Shape::Number => Kind::Number,
            Shape::Word => names.find(token.text()).map_or_else(
                || Word::named(token.text(), false).map_or(Kind::Any, Word::gives),
                super::names::Name::kind,
            ),
            Shape::Sign(')') => self.call(last, names),
            Shape::Sign(']') => self.brackets(last, names),
            Shape::Sign('}') if self.is_map(last) => Kind::Map,
            _ => Kind::Any,
        }
    }

    fn call(&self, last: usize, names: &Names<'a>) -> Kind {
        let Some(open) = self.opening(last) else {
            return Kind::Any;
        };
        match self.called(open) {
            Some(word) => word.gives(),
            None if self.ends_value(open) => Kind::Any,
            None => self.kind(open + 1..last, names),
        }
    }

    /// The word whose arguments start at the bracket `open`.
    pub(super) fn called(&self, open: usize) -> Option<Word> {
        let at = open.checked_sub(1)?;
        let name = self.token(at).filter(|name| name.shape() == Shape::Word)?;
        Word::named(name.text(), self.follows_dot(at)).filter(|word| word.is_call())
    }

    pub(super) fn follows_dot(&self, index: usize) -> bool {
        let dot = |back: usize| {
            index
                .checked_sub(back)
                .and_then(|at| self.token(at))
                .is_some_and(|token| token.is('.'))
        };
        // Two of them are a range, `0..9`.
        dot(1) && !dot(2)
    }

    /// A list, or one entry of what stands before the brackets.
    fn brackets(&self, last: usize, names: &Names<'a>) -> Kind {
        let Some(open) = self.opening(last) else {
            return Kind::Any;
        };
        if !self.ends_value(open) {
            return Kind::List;
        }
        self.entry(open - 1, names)
    }

    /// Whether a value ends right before `index`.
    fn ends_value(&self, index: usize) -> bool {
        let before = index.checked_sub(1).and_then(|at| self.token(at));
        before.is_some_and(|token| match token.shape() {
            Shape::Word => Word::named(token.text(), false)
                .is_none_or(|word| !matches!(word.sort(), losos_editor_core::Sort::Keyword)),
            Shape::Text(_) | Shape::Sign(')' | ']') => true,
            _ => false,
        })
    }

    fn is_map(&self, last: usize) -> bool {
        self.opening(last)
            .and_then(|open| open.checked_sub(1))
            .and_then(|at| self.token(at))
            .is_some_and(|token| token.is('#'))
    }

    /// What the entries of the list that `range` gives are.
    pub(super) fn holds(&self, range: Range<usize>, names: &Names<'a>) -> Kind {
        let ranges = |index: usize| {
            [index, index + 1]
                .iter()
                .all(|at| self.token(*at).is_some_and(|token| token.is('.')))
        };
        if range.clone().any(ranges) {
            return Kind::Number;
        }
        range
            .end
            .checked_sub(1)
            .filter(|last| range.contains(last))
            .map_or(Kind::Any, |last| self.entry(last, names))
    }

    /// What one entry of the value that ends with token `last` is.
    fn entry(&self, last: usize, names: &Names<'a>) -> Kind {
        let Some(token) = self.token(last) else {
            return Kind::Any;
        };
        match token.shape() {
            Shape::Text(_) => Kind::Text,
            Shape::Word => match names.find(token.text()) {
                Some(name) if name.kind() == Kind::Text => Kind::Text,
                Some(name) => name.holds(),
                None if self.kind_of(last, names) == Kind::Text => Kind::Text,
                None => Kind::Any,
            },
            Shape::Sign(')') => self.opening(last).map_or(Kind::Any, |open| {
                match self.called(open).map(Word::name) {
                    Some("find_all" | "split" | "keys") => Kind::Text,
                    Some("range") => Kind::Number,
                    Some("extract") => self.entry(open.saturating_sub(3), names),
                    _ => Kind::Any,
                }
            }),
            Shape::Sign(']') => match self.opening(last) {
                Some(open) if !self.ends_value(open) && open + 1 < last => {
                    self.first(open + 1, last, names)
                }
                _ => Kind::Any,
            },
            _ => Kind::Any,
        }
    }

    /// What the first entry of a written list is.
    fn first(&self, from: usize, to: usize, names: &Names<'a>) -> Kind {
        let mut depth = 0_i32;
        let end = (from..to).find(|index| {
            let Some(token) = self.token(*index) else {
                return true;
            };
            match token.shape() {
                Shape::Sign('(' | '[' | '{') => depth += 1,
                Shape::Sign(')' | ']' | '}') => depth -= 1,
                _ => {}
            }
            depth == 0 && token.is(',')
        });
        self.kind(from..end.unwrap_or(to), names)
    }
}
