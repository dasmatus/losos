//! The pieces of a script.

use super::{Dialect, Mode, Reader};
use crate::token::{Shape, Token, Zone};

impl Reader<'_> {
    pub(super) fn code(&mut self, at: usize) -> usize {
        let rest = self.rest(at);
        let Some(letter) = rest.chars().next() else {
            return at;
        };
        let after = at + letter.len_utf8();
        if letter.is_whitespace() {
            return after;
        }
        if let Some(end) = self.comment(at) {
            return end;
        }
        match letter {
            '"' | '\'' => self.quoted(at, letter, true),
            '`' => {
                self.enter(Mode::Template, after);
                self.piece_of_template(at, after)
            }
            '/' if !self.after_value() => self.pattern(at),
            '<' if self.opens_tag(rest) => self.open_tag(at),
            '{' => {
                self.push(Shape::Sign('{'), at, after);
                self.enter(Mode::Code, after);
                after
            }
            '}' => {
                self.leave(after);
                match self.mode() {
                    // The rest of a text in backquotes is a piece again.
                    Mode::Template => self.piece_of_template(at, after),
                    _ => self.push(Shape::Sign('}'), at, after),
                }
            }
            '0'..='9' => {
                let digit = |letter: char| letter.is_alphanumeric() || matches!(letter, '.' | '_');
                self.push(Shape::Number, at, at + Self::run(rest, digit))
            }
            _ if Self::starts_word(letter) => {
                self.push(Shape::Word, at, at + Self::run(rest, Self::in_word))
            }
            '=' if rest.starts_with("=>") => self.push(Shape::Arrow, at, at + 2),
            '?' if rest.starts_with("?.") => self.push(Shape::Sign('.'), at, at + 2),
            '.' if rest.starts_with("...") => self.push(Shape::Sign('…'), at, at + 3),
            _ => self.push(Shape::Sign(letter), at, after),
        }
    }

    pub(super) fn starts_word(letter: char) -> bool {
        letter.is_alphabetic() || matches!(letter, '_' | '$')
    }

    pub(crate) fn in_word(letter: char) -> bool {
        letter.is_alphanumeric() || matches!(letter, '_' | '$')
    }

    /// How many bytes at the start hold.
    pub(super) fn run(rest: &str, holds: impl Fn(char) -> bool) -> usize {
        rest.find(|letter| !holds(letter)).unwrap_or(rest.len())
    }

    fn after_value(&self) -> bool {
        self.tokens.last().is_some_and(Token::ends_value)
    }

    fn opens_tag(&self, rest: &str) -> bool {
        let next = rest.chars().nth(1);
        self.dialect == Dialect::Jsx
            && !self.after_value()
            && next.is_none_or(|next| next.is_alphabetic() || matches!(next, '>' | '/' | '\n'))
    }

    fn comment(&mut self, at: usize) -> Option<usize> {
        let rest = self.rest(at);
        let long = if rest.starts_with("//") {
            rest.find('\n').unwrap_or(rest.len())
        } else if rest.starts_with("/*") {
            rest.find("*/").map_or(rest.len(), |end| end + 2)
        } else {
            return None;
        };
        self.quiet.push(at..at + long);
        Some(at + long)
    }

    /// `/letters/flags`, on one line.
    fn pattern(&mut self, at: usize) -> usize {
        let line = self.rest(at).split('\n').next().unwrap_or_default();
        let mut escaped = false;
        let end = line.char_indices().skip(1).find(|(_, letter)| {
            let ends = *letter == '/' && !escaped;
            escaped = *letter == '\\' && !escaped;
            ends
        });
        let to = at + end.map_or(line.len(), |(end, _)| end + 1);
        self.quiet.push(at..to);
        self.push(Shape::Number, at, to)
    }

    /// A text in quotes. In a script it ends with its line at the latest.
    pub(super) fn quoted(&mut self, at: usize, quote: char, script: bool) -> usize {
        let rest = self.rest(at);
        let mut escaped = false;
        for (place, letter) in rest.char_indices().skip(1) {
            if letter == quote && !escaped {
                return self.push(Shape::Text { closed: true }, at, at + place + 1);
            }
            if script && letter == '\n' {
                return self.push(Shape::Text { closed: false }, at, at + place);
            }
            escaped = script && letter == '\\' && !escaped;
        }
        self.push(Shape::Text { closed: false }, at, at + rest.len())
    }

    pub(super) fn template(&mut self, at: usize) -> usize {
        self.piece_of_template(at, at)
    }

    /// A piece of a text in backquotes, up to its end or to a `${`.
    fn piece_of_template(&mut self, from: usize, at: usize) -> usize {
        let rest = self.rest(at);
        let mut escaped = false;
        for (place, letter) in rest.char_indices() {
            if !escaped && letter == '`' {
                let end = self.push(Shape::Text { closed: true }, from, at + place + 1);
                self.leave(end);
                return end;
            }
            if !escaped && rest.get(place..).is_some_and(|rest| rest.starts_with("${")) {
                let end = self.push(Shape::Text { closed: true }, from, at + place);
                self.enter(Mode::Code, end + 2);
                return end + 2;
            }
            escaped = letter == '\\' && !escaped;
        }
        self.push(Shape::Text { closed: false }, from, at + rest.len())
    }

    /// Whether the piece is code, not part of a tag or a text.
    pub(crate) fn is_code(&self, index: usize) -> bool {
        self.token(index)
            .is_some_and(|token| token.zone() == Zone::Code)
    }
}
