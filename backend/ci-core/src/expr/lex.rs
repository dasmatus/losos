//! An expression's text cut into tokens.

use super::loose::Loose;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// One token.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Tok {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Ident(String),
    Dot,
    Star,
    LBracket,
    RBracket,
    LParen,
    RParen,
    Comma,
    Not,
    Op(&'static str),
}

/// Walks the characters once, left to right.
pub(super) struct Lexer {
    chars: Vec<char>,
    i: usize,
    out: Vec<Tok>,
}

impl Lexer {
    /// The tokens of `src`, or what is wrong with it.
    pub(super) fn lex(src: &str) -> Result<Vec<Tok>, String> {
        let mut lexer = Lexer {
            chars: src.chars().collect(),
            i: 0,
            out: Vec::new(),
        };
        while let Some(&ch) = lexer.chars.get(lexer.i) {
            lexer.step(ch)?;
        }
        Ok(lexer.out)
    }

    fn peek(&self, ahead: usize) -> Option<char> {
        self.chars.get(self.i + ahead).copied()
    }

    fn push(&mut self, tok: Tok, width: usize) {
        self.out.push(tok);
        self.i += width;
    }

    /// A `.` that starts a number rather than a property, as in `.5`.
    fn dot_is_number(&self) -> bool {
        self.peek(1).is_some_and(|next| next.is_ascii_digit())
            && !self.out.last().is_some_and(|last| {
                matches!(
                    last,
                    Tok::Ident(_) | Tok::RBracket | Tok::RParen | Tok::Star
                )
            })
    }

    fn step(&mut self, ch: char) -> Result<(), String> {
        let next = self.peek(1);
        match ch {
            _ if ch.is_whitespace() => self.i += 1,
            '\'' => self.string()?,
            '.' if !self.dot_is_number() => self.push(Tok::Dot, 1),
            '*' => self.push(Tok::Star, 1),
            '[' => self.push(Tok::LBracket, 1),
            ']' => self.push(Tok::RBracket, 1),
            '(' => self.push(Tok::LParen, 1),
            ')' => self.push(Tok::RParen, 1),
            ',' => self.push(Tok::Comma, 1),
            '!' if next == Some('=') => self.push(Tok::Op("!="), 2),
            '!' => self.push(Tok::Not, 1),
            '=' if next == Some('=') => self.push(Tok::Op("=="), 2),
            '<' if next == Some('=') => self.push(Tok::Op("<="), 2),
            '<' => self.push(Tok::Op("<"), 1),
            '>' if next == Some('=') => self.push(Tok::Op(">="), 2),
            '>' => self.push(Tok::Op(">"), 1),
            '&' if next == Some('&') => self.push(Tok::Op("&&"), 2),
            '|' if next == Some('|') => self.push(Tok::Op("||"), 2),
            _ if ch.is_ascii_digit() || matches!(ch, '.' | '-' | '+') => self.number()?,
            _ if ch.is_alphabetic() || ch == '_' => self.word(),
            other => return Err(format!("unexpected {other:?}")),
        }
        Ok(())
    }

    /// A quoted string; `''` inside it is one quote.
    fn string(&mut self) -> Result<(), String> {
        let mut text = String::new();
        self.i += 1;
        loop {
            match self.peek(0) {
                None => return Err("a string is not closed".into()),
                Some('\'') if self.peek(1) == Some('\'') => {
                    text.push('\'');
                    self.i += 2;
                }
                Some('\'') => {
                    self.i += 1;
                    break;
                }
                Some(ch) => {
                    text.push(ch);
                    self.i += 1;
                }
            }
        }
        self.out.push(Tok::Str(text));
        Ok(())
    }

    fn number(&mut self) -> Result<(), String> {
        let start = self.i;
        self.i += 1;
        while let Some(ch) = self.peek(0) {
            let sign_of_exponent =
                matches!(ch, '-' | '+') && matches!(self.chars[self.i - 1], 'e' | 'E');
            if !(ch.is_ascii_alphanumeric() || ch == '.' || sign_of_exponent) {
                break;
            }
            self.i += 1;
        }
        let text: String = self.chars[start..self.i].iter().collect();
        let value = Loose::parse_number(&text).ok_or_else(|| format!("{text} is not a number"))?;
        self.out.push(Tok::Num(value));
        Ok(())
    }

    fn word(&mut self) {
        let start = self.i;
        while self
            .peek(0)
            .is_some_and(|ch| ch.is_alphanumeric() || ch == '_' || ch == '-')
        {
            self.i += 1;
        }
        let word: String = self.chars[start..self.i].iter().collect();
        self.out.push(match word.as_str() {
            "null" => Tok::Null,
            "true" => Tok::Bool(true),
            "false" => Tok::Bool(false),
            "NaN" => Tok::Num(f64::NAN),
            "Infinity" => Tok::Num(f64::INFINITY),
            _ => Tok::Ident(word),
        });
    }
}
