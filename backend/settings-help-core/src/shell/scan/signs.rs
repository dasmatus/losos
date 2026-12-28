//! The signs between the words of a command.

use alloc::{string::String, vec, vec::Vec};

use super::{
    super::{
        frame::{Frame, Kind},
        slip::Slip,
    },
    Expects, Scan,
};

impl Scan<'_> {
    pub(super) fn in_code(&mut self, letter: char) {
        if self.shared(letter) {
            // `$name` and `$(…)` may stand where a command does.
            let opened = matches!(self.inside(), Some(Kind::Output | Kind::Ticks));
            if self.expects == Expects::Command && letter != '`' && !opened {
                self.expects = Expects::Argument;
                self.name_letters();
            }
            return;
        }
        match letter {
            '\n' => {
                self.pass(1);
                self.end_command();
                self.texts();
            }
            _ if letter.is_whitespace() => {
                self.pass(letter.len_utf8());
            }
            '\'' => self.single(),
            '"' => self.push(Kind::Quotes, 1),
            '#' => {
                let line = self.rest().find('\n');
                self.silent = line.is_none();
                self.pass(line.unwrap_or(usize::MAX - self.at));
            }
            ';' | '&' | '|' => self.separator(),
            '<' | '>' => self.redirect(),
            '(' => {
                self.push(Kind::Shell, 1);
                self.expects = Expects::Command;
            }
            ')' => self.close_bracket(),
            _ => self.word(),
        }
    }

    fn name_letters(&mut self) {
        let rest = self.rest();
        let end = rest.find(|letter: char| !(letter.is_alphanumeric() || letter == '_'));
        self.pass(end.unwrap_or(rest.len()));
    }

    fn end_command(&mut self) {
        if self.expects != Expects::Pattern {
            self.expects = Expects::Command;
        }
    }

    fn separator(&mut self) {
        let rest = self.rest();
        let between = [";;&", ";;", ";&"];
        let case = between.into_iter().find(|sign| rest.starts_with(sign));
        if let Some(sign) = case.filter(|_| self.inside() == Some(Kind::Case)) {
            self.pass(sign.len());
            self.expects = Expects::Pattern;
            return;
        }
        self.pass(1);
        self.end_command();
    }

    pub(super) fn single(&mut self) {
        let close = self.rest().get(1..).unwrap_or_default().find('\'');
        if let Some(close) = close {
            self.pass(close + 2);
            if self.expects == Expects::Command {
                self.expects = Expects::Argument;
            }
            return;
        }
        let range = self.pass(1);
        self.silent = true;
        self.wrong(range, Slip::Quote, Vec::new());
    }

    /// `<<END` starts a text on the next line; the rest name a file.
    fn redirect(&mut self) {
        let rest = self.rest();
        let text = rest.starts_with("<<") && !rest.starts_with("<<<");
        if !text {
            let signs = |letter: char| !matches!(letter, '<' | '>' | '&' | '|');
            self.pass(rest.find(signs).unwrap_or(rest.len()));
            let command = self.expects == Expects::Command;
            self.expects = Expects::File(command);
            return;
        }
        let dash = usize::from(rest.starts_with("<<-"));
        let after = rest.get(2 + dash..).unwrap_or_default();
        let blank = after.len() - after.trim_start_matches(' ').len();
        let after = after.trim_start_matches(' ');
        let ends = |letter: char| letter.is_whitespace() || ";&|<>()".contains(letter);
        let length = after.find(ends).unwrap_or(after.len());
        let end: String = after.get(..length).unwrap_or_default().into();
        self.waiting.push(end.replace(['"', '\'', '\\'], ""));
        self.pass(2 + dash + blank + length);
    }

    /// Passes over the texts whose command ended with this line.
    fn texts(&mut self) {
        for end in core::mem::take(&mut self.waiting) {
            loop {
                let rest = self.rest();
                let Some(line) = rest.split_inclusive('\n').next() else {
                    self.silent = true;
                    return;
                };
                self.pass(line.len());
                if line.trim() == end {
                    break;
                }
            }
        }
    }

    fn close_bracket(&mut self) {
        let range = self.pass(1);
        match self.inside() {
            Some(Kind::Shell) => {
                self.open.pop();
                // `name() {` and `if ( … ) then` go on with a keyword.
                self.expects = Expects::Command;
            }
            Some(Kind::Output) => {
                self.open.pop();
                self.expects = Expects::Argument;
            }
            Some(Kind::Case) => self.expects = Expects::Command,
            _ => self.close_early(range, ")"),
        }
    }

    /// Something ends that is not the last thing opened.
    pub(super) fn close_early(&mut self, range: core::ops::Range<usize>, close: &'static str) {
        let last: Option<Frame> = self.open.last().cloned();
        let outer = self.open.iter().any(|open| open.kind().end() == close);
        if let Some(last) = last.filter(|_| outer) {
            let opener = self.text.get(last.range().clone()).unwrap_or_default();
            let holes = vec![("open", opener), ("close", last.kind().end())];
            self.wrong(last.range().clone(), Slip::Open, holes);
            return;
        }
        self.wrong(range, Slip::Stray, vec![("word", close)]);
    }
}
