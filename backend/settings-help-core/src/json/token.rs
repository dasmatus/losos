//! The words and signs of a JSON file.

use alloc::vec::Vec;
use core::ops::Range;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Sign {
    Open,
    Close,
    ListOpen,
    ListClose,
    Colon,
    Comma,
    Text,
    /// Text whose closing quote is missing.
    OpenText,
    /// A number, `true`, `false`, `null`, or a word that is none of these.
    Word,
}

#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(range), copy(sign), new)]
pub(super) struct Token {
    sign: Sign,
    range: Range<usize>,
}

impl Token {
    pub(super) fn all(text: &str) -> Vec<Token> {
        let mut found = Vec::new();
        let mut at = 0;
        while let Some(rest) = text.get(at..) {
            let blank = rest.len() - rest.trim_start().len();
            let rest = rest.trim_start();
            let Some(first) = rest.chars().next() else {
                break;
            };
            let (sign, length) = Self::first(first, rest);
            let start = at + blank;
            at = start + length;
            found.push(Token::new(sign, start..at));
        }
        found
    }

    /// Whether it can stand as a whole value.
    pub(super) fn is_plain(&self) -> bool {
        matches!(self.sign, Sign::Text | Sign::OpenText | Sign::Word)
    }

    /// The letters between the quotes of a text.
    pub(super) fn inside(&self) -> Range<usize> {
        let closed = usize::from(self.sign == Sign::Text);
        self.range.start + 1..self.range.end - closed
    }

    fn first(first: char, rest: &str) -> (Sign, usize) {
        match first {
            '{' => (Sign::Open, 1),
            '}' => (Sign::Close, 1),
            '[' => (Sign::ListOpen, 1),
            ']' => (Sign::ListClose, 1),
            ':' => (Sign::Colon, 1),
            ',' => (Sign::Comma, 1),
            '"' => Self::text(rest),
            _ => {
                let ends = |letter: char| letter.is_whitespace() || "{}[]:,\"".contains(letter);
                (Sign::Word, rest.find(ends).unwrap_or(rest.len()))
            }
        }
    }

    /// A text may not hold a line break, so an open one ends with its line.
    fn text(rest: &str) -> (Sign, usize) {
        let mut escaped = false;
        for (at, letter) in rest.char_indices().skip(1) {
            match letter {
                '\n' => return (Sign::OpenText, at),
                _ if escaped => escaped = false,
                '\\' => escaped = true,
                '"' => return (Sign::Text, at + 1),
                _ => {}
            }
        }
        (Sign::OpenText, rest.len())
    }
}
