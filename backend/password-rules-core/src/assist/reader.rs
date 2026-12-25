//! The words and signs of a script, with where each stands. It reads what
//! is there and never fails, because a script being written is unfinished.

use alloc::vec::Vec;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Shape {
    Word,
    Number,
    /// A text in quotes, and whether its end is there.
    Text(bool),
    /// A comment, and whether something can follow it on its line.
    Comment(bool),
    Sign(char),
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Token<'a> {
    shape: Shape,
    text: &'a str,
    from: usize,
}

impl<'a> Token<'a> {
    pub(super) fn shape(&self) -> Shape {
        self.shape
    }

    pub(super) fn text(&self) -> &'a str {
        self.text
    }

    pub(super) fn from(&self) -> usize {
        self.from
    }

    pub(super) fn to(&self) -> usize {
        self.from + self.text.len()
    }

    pub(super) fn is(&self, sign: char) -> bool {
        self.shape == Shape::Sign(sign)
    }

    pub(super) fn is_word(&self, word: &str) -> bool {
        self.shape == Shape::Word && self.text == word
    }

    /// Whether a place in it is in a text or a comment, where no word of
    /// the language stands.
    fn quiet_at(&self, at: usize) -> bool {
        let open = match self.shape {
            Shape::Text(closed) | Shape::Comment(closed) => !closed,
            _ => return false,
        };
        self.from < at && (at < self.to() || (open && at == self.to()))
    }
}

#[derive(Debug)]
pub(super) struct Reader<'a> {
    script: &'a str,
    tokens: Vec<Token<'a>>,
    comments: Vec<Token<'a>>,
}

impl<'a> Reader<'a> {
    pub(super) fn new(script: &'a str) -> Reader<'a> {
        let mut reader = Reader {
            script,
            tokens: Vec::new(),
            comments: Vec::new(),
        };
        let mut at = 0;
        while let Some(rest) = script.get(at..) {
            let Some(first) = rest.chars().next() else {
                break;
            };
            if first.is_whitespace() {
                at += first.len_utf8();
                continue;
            }
            let (shape, length) = Self::next(rest, first);
            let token = Token {
                shape,
                text: rest.get(..length).unwrap_or(rest),
                from: at,
            };
            match shape {
                Shape::Comment(_) => reader.comments.push(token),
                _ => reader.tokens.push(token),
            }
            at += length;
        }
        reader
    }

    fn next(rest: &str, first: char) -> (Shape, usize) {
        if rest.starts_with("//") {
            return (Shape::Comment(false), rest.find('\n').unwrap_or(rest.len()));
        }
        if rest.starts_with("/*") {
            let end = rest.find("*/").map(|end| end + 2);
            return (Shape::Comment(end.is_some()), end.unwrap_or(rest.len()));
        }
        let run = |keeps: fn(char) -> bool| rest.find(|letter| !keeps(letter));
        match first {
            '"' | '`' => Self::quoted(rest, first),
            _ if first.is_ascii_digit() => {
                let end = run(|letter| letter.is_ascii_alphanumeric() || letter == '_');
                (Shape::Number, end.unwrap_or(rest.len()))
            }
            _ if first.is_alphabetic() || first == '_' => {
                let end = run(|letter| letter.is_alphanumeric() || letter == '_');
                (Shape::Word, end.unwrap_or(rest.len()))
            }
            _ => (Shape::Sign(first), first.len_utf8()),
        }
    }

    /// Only a text in backquotes goes on over the end of a line.
    fn quoted(rest: &str, quote: char) -> (Shape, usize) {
        let mut escaped = false;
        for (at, letter) in rest.char_indices().skip(1) {
            if escaped {
                escaped = false;
            } else if letter == '\\' && quote == '"' {
                escaped = true;
            } else if letter == quote {
                return (Shape::Text(true), at + 1);
            } else if letter == '\n' && quote == '"' {
                return (Shape::Text(false), at);
            }
        }
        (Shape::Text(false), rest.len())
    }

    pub(super) fn script(&self) -> &'a str {
        self.script
    }

    pub(super) fn token(&self, index: usize) -> Option<&Token<'a>> {
        self.tokens.get(index)
    }

    pub(super) fn tokens(&self) -> &[Token<'a>] {
        &self.tokens
    }

    /// How many tokens end at or before a byte.
    pub(super) fn before(&self, at: usize) -> usize {
        self.tokens.partition_point(|token| token.to() <= at)
    }

    /// Whether a byte is inside a text or a comment.
    pub(super) fn quiet(&self, at: usize) -> bool {
        let inside = |tokens: &[Token<'a>]| {
            let next = tokens.partition_point(|token| token.from() < at);
            next.checked_sub(1)
                .and_then(|last| tokens.get(last))
                .is_some_and(|token| token.quiet_at(at))
        };
        inside(&self.tokens) || inside(&self.comments)
    }

    /// The bracket that opens what the one at `close` closes.
    pub(super) fn opening(&self, close: usize) -> Option<usize> {
        let mut depth = 0_usize;
        for index in (0..=close).rev() {
            match self.token(index)?.shape() {
                Shape::Sign(')' | ']' | '}') => depth += 1,
                Shape::Sign('(' | '[' | '{') => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        return Some(index);
                    }
                }
                _ => {}
            }
        }
        None
    }
}
