//! A formula's text as tokens that know where they stand. It reads what
//! `losos-sheets-core` reads, and goes on where that stops.

use alloc::vec::Vec;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Shape {
    Number,
    /// A column, a cell, a function or a word such as `AND`.
    Name,
    /// A text in quotes, whose last quote may be missing.
    Text {
        closed: bool,
    },
    Operator,
    Open,
    Close,
    Comma,
    Colon,
    /// Nothing a formula holds.
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(copy(shape), get(from, to, text))]
pub(crate) struct Token<'a> {
    shape: Shape,
    from: usize,
    to: usize,
    text: &'a str,
}

impl<'a> Token<'a> {
    /// The tokens of a formula from a byte of it on.
    pub(crate) fn all(text: &'a str, start: usize) -> Vec<Token<'a>> {
        let mut tokens = Vec::new();
        let mut at = start;
        while let Some(first) = text.get(at..).and_then(|rest| rest.chars().next()) {
            if first.is_whitespace() {
                at += first.len_utf8();
                continue;
            }
            let (shape, length) = Token::read(&text[at..], first);
            let to = at + length;
            tokens.push(Token {
                shape,
                from: at,
                to,
                text: &text[at..to],
            });
            at = to;
        }
        tokens
    }

    /// What starts here, and its length in bytes.
    fn read(rest: &str, first: char) -> (Shape, usize) {
        let run =
            |goes_on: fn(char) -> bool| rest.find(|letter| !goes_on(letter)).unwrap_or(rest.len());
        match first {
            '0'..='9' | '.' => (
                Shape::Number,
                run(|letter| letter.is_ascii_digit() || letter == '.'),
            ),
            '"' | '\'' => match rest[1..].find(first) {
                Some(end) => (Shape::Text { closed: true }, end + 2),
                None => (Shape::Text { closed: false }, rest.len()),
            },
            '(' => (Shape::Open, 1),
            ')' => (Shape::Close, 1),
            ',' | ';' => (Shape::Comma, 1),
            ':' => (Shape::Colon, 1),
            _ if ["<=", ">=", "<>", "!="]
                .iter()
                .any(|two| rest.starts_with(two)) =>
            {
                (Shape::Operator, 2)
            }
            '+' | '-' | '*' | '/' | '%' | '^' | '&' | '=' | '<' | '>' => (Shape::Operator, 1),
            _ if Token::in_name(first) => (Shape::Name, run(Token::in_name)),
            _ => (Shape::Unknown, first.len_utf8()),
        }
    }

    /// Letters beyond English ones are kept in a name, which is then said to
    /// be no column, and not cut into pieces.
    fn in_name(letter: char) -> bool {
        letter.is_alphanumeric() || matches!(letter, '_' | '.')
    }

    pub(crate) fn is_word(self, words: &[&str]) -> bool {
        self.shape == Shape::Name
            && words
                .iter()
                .any(|word| self.text.eq_ignore_ascii_case(word))
    }

    /// Whether a value ends with it, so that an operator follows.
    pub(crate) fn ends_value(self) -> bool {
        match self.shape {
            Shape::Number | Shape::Text { .. } | Shape::Close => true,
            Shape::Name => !self.is_word(&["AND", "OR", "NOT"]),
            _ => false,
        }
    }
}
