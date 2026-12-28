//! The words and signs of a Nix file, comments left out.

use alloc::vec::Vec;
use core::{iter::Peekable, ops::Range, str::CharIndices};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Sign {
    /// A name with its dots, a number, `true` or `null`.
    Word,
    /// Text in double quotes.
    Text,
    /// Text whose closing quote is missing.
    OpenText,
    Equals,
    Semicolon,
    Colon,
    Open,
    Close,
    ListOpen,
    ListClose,
    /// Anything a file of settings has no use for.
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(range), copy(sign), new)]
pub(super) struct Token {
    sign: Sign,
    range: Range<usize>,
}

/// What is left to read of a text.
#[derive(Debug)]
pub(super) struct Lexer<'a> {
    text: &'a str,
    rest: Peekable<CharIndices<'a>>,
}

impl<'a> Lexer<'a> {
    pub(super) fn tokens(text: &'a str) -> Vec<Token> {
        let mut lexer = Lexer {
            text,
            rest: text.char_indices().peekable(),
        };
        let mut found = Vec::new();
        while let Some((at, letter)) = lexer.rest.next() {
            if letter.is_whitespace() {
                continue;
            }
            if letter == '#' {
                lexer.skip(|next| next != '\n');
                continue;
            }
            let sign = lexer.sign(letter);
            let end = lexer.here();
            found.push(Token::new(sign, at..end));
        }
        found
    }

    /// Whether a place is in a comment.
    pub(super) fn in_comment(text: &str, at: usize) -> bool {
        let before = text.get(..at).unwrap_or_default();
        let line = before.rsplit('\n').next().unwrap_or_default();
        let mut quoted = false;
        let mut escaped = false;
        for letter in line.chars() {
            match letter {
                _ if escaped => escaped = false,
                '\\' if quoted => escaped = true,
                '"' => quoted = !quoted,
                '#' if !quoted => return true,
                _ => {}
            }
        }
        false
    }

    fn here(&mut self) -> usize {
        self.rest.peek().map_or(self.text.len(), |(at, _)| *at)
    }

    fn skip(&mut self, wanted: impl Fn(char) -> bool) {
        while self.rest.next_if(|(_, letter)| wanted(*letter)).is_some() {}
    }

    fn sign(&mut self, letter: char) -> Sign {
        match letter {
            '=' => Sign::Equals,
            ';' => Sign::Semicolon,
            ':' => Sign::Colon,
            '{' => Sign::Open,
            '}' => Sign::Close,
            '[' => Sign::ListOpen,
            ']' => Sign::ListClose,
            '"' => self.quoted(),
            _ if Self::is_word(letter) => {
                self.skip(Self::is_word);
                Sign::Word
            }
            _ => Sign::Other,
        }
    }

    fn is_word(letter: char) -> bool {
        letter.is_alphanumeric() || matches!(letter, '.' | '_' | '-')
    }

    /// A text ends on its own line: a setting may not span two.
    fn quoted(&mut self) -> Sign {
        while let Some((_, letter)) = self.rest.next_if(|(_, letter)| *letter != '\n') {
            match letter {
                '"' => return Sign::Text,
                '\\' => {
                    self.rest.next_if(|(_, letter)| *letter != '\n');
                }
                _ => {}
            }
        }
        Sign::OpenText
    }
}
