//! Reads a command as far as it goes: what is open at its end, the
//! variables it sets, and the first thing a shell would refuse.

use alloc::{
    string::{String, ToString},
    vec,
    vec::Vec,
};
use core::ops::Range;

use super::{
    frame::{Frame, Kind},
    slip::Slip,
};

mod signs;
mod words;

pub(super) type Wrong = (Range<usize>, Slip, Vec<(&'static str, String)>);

/// What the next word is taken as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Expects {
    /// A program, a builtin or a keyword.
    Command,
    /// An argument.
    Argument,
    /// The name of a variable, after `for` and `read`.
    Name,
    /// The file of a redirection, and what comes after it.
    File(bool),
    /// A pattern of `case`.
    Pattern,
}

#[derive(Debug, losos_fields::Fields)]
#[fields(get(own, flaw), copy(expects, silent))]
pub(super) struct Scan<'a> {
    text: &'a str,
    at: usize,
    open: Vec<Frame>,
    expects: Expects,
    /// The variables it sets, in order.
    own: Vec<String>,
    /// The endings of the texts (`<<END`) that start on the next line.
    waiting: Vec<String>,
    /// It ends in a comment, in single quotes or in such a text.
    silent: bool,
    flaw: Option<Wrong>,
}

impl<'a> Scan<'a> {
    pub(super) fn read(text: &'a str) -> Scan<'a> {
        let mut scan = Scan {
            text,
            at: 0,
            open: Vec::new(),
            expects: Expects::Command,
            own: Vec::new(),
            waiting: Vec::new(),
            silent: false,
            flaw: None,
        };
        while scan.flaw.is_none() {
            let Some(letter) = scan.peek() else {
                break;
            };
            scan.step(letter);
        }
        scan.finish();
        scan
    }

    pub(super) fn inside(&self) -> Option<Kind> {
        self.open.last().map(Frame::kind)
    }

    fn rest(&self) -> &'a str {
        self.text.get(self.at..).unwrap_or_default()
    }

    fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    /// Passes over `length` bytes and says where they stood.
    fn pass(&mut self, length: usize) -> Range<usize> {
        let start = self.at;
        self.at = (start + length).min(self.text.len());
        start..self.at
    }

    fn push(&mut self, kind: Kind, length: usize) {
        let range = self.pass(length);
        let frame = Frame::build().kind(kind).range(range).begun(false);
        self.open.push(frame.done());
    }

    fn step(&mut self, letter: char) {
        match self.inside() {
            Some(Kind::Quotes) => self.in_quotes(letter),
            Some(Kind::Value) => self.in_value(letter),
            _ => self.in_code(letter),
        }
    }

    /// `$`, `` ` `` and `\` mean the same in code and in double quotes.
    fn shared(&mut self, letter: char) -> bool {
        let rest = self.rest();
        match letter {
            '\\' => {
                let next = rest.chars().nth(1).map_or(0, char::len_utf8);
                self.pass(1 + next);
            }
            '$' if rest.starts_with("$(") => {
                self.push(Kind::Output, 2);
                self.expects = Expects::Command;
            }
            '$' if rest.starts_with("${") => self.push(Kind::Value, 2),
            '$' => {
                self.pass(1);
            }
            '`' => {
                let within = self
                    .open
                    .iter()
                    .rposition(|open| open.kind() == Kind::Ticks);
                if let Some(within) = within {
                    self.open.truncate(within);
                    self.pass(1);
                    self.expects = Expects::Argument;
                } else {
                    self.push(Kind::Ticks, 1);
                    self.expects = Expects::Command;
                }
            }
            _ => return false,
        }
        true
    }

    fn in_quotes(&mut self, letter: char) {
        if self.shared(letter) {
            return;
        }
        self.pass(letter.len_utf8());
        if letter == '"' {
            self.open.pop();
            if self.expects == Expects::Command {
                self.expects = Expects::Argument;
            }
        }
    }

    fn in_value(&mut self, letter: char) {
        if self.shared(letter) {
            return;
        }
        if letter == '"' {
            self.push(Kind::Quotes, 1);
            return;
        }
        let quoted = self.open.iter().any(|open| open.kind() == Kind::Quotes);
        if letter == '\'' && !quoted {
            self.single();
            return;
        }
        self.pass(letter.len_utf8());
        if letter == '}' {
            self.open.pop();
        }
    }

    fn wrong(&mut self, range: Range<usize>, slip: Slip, holes: Vec<(&'static str, &str)>) {
        let holes = holes.into_iter();
        let holes = holes
            .map(|(name, value)| (name, value.to_string()))
            .collect();
        self.flaw.get_or_insert((range, slip, holes));
    }

    /// What is still open at the end.
    fn finish(&mut self) {
        let Some(frame) = self.open.last().cloned() else {
            return;
        };
        let range = frame.range().clone();
        if frame.kind() == Kind::Quotes {
            self.wrong(range, Slip::Quote, Vec::new());
            return;
        }
        let opener = self.text.get(range.clone()).unwrap_or_default();
        let holes = vec![("open", opener), ("close", frame.kind().end())];
        self.wrong(range, Slip::Open, holes);
    }
}
