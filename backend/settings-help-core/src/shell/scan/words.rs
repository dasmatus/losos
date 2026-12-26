//! The words of a command: keywords, variables it sets, arguments.

use alloc::vec;

use super::{
    super::{frame::Kind, slip::Slip},
    Expects, Scan,
};

impl Scan<'_> {
    pub(super) fn word(&mut self) {
        let rest = self.rest();
        let ends = |letter: char| letter.is_whitespace() || ";&|<>()\"'$`\\".contains(letter);
        let length = rest.find(ends).unwrap_or(rest.len());
        let word = rest.get(..length).unwrap_or_default();
        let next = rest.get(length..).and_then(|rest| rest.chars().next());
        // `"fi"x` and `fi$x` are arguments, not `fi`.
        let whole = !next.is_some_and(|letter| "\"'$`\\".contains(letter));
        let range = self.pass(length);
        match self.expects {
            Expects::File(command) => {
                self.expects = if command {
                    Expects::Command
                } else {
                    Expects::Argument
                };
            }
            Expects::Name => {
                self.sets(word);
                self.expects = Expects::Argument;
            }
            Expects::Pattern if word == "esac" => self.end(range, Kind::Case),
            Expects::Pattern => {}
            Expects::Argument => self.argument(word),
            Expects::Command => self.command(range, word, whole),
        }
    }

    fn sets(&mut self, name: &str) {
        let named = name.starts_with(|letter: char| letter.is_alphabetic() || letter == '_');
        let plain = |letter: char| letter.is_alphanumeric() || letter == '_';
        if named && name.chars().all(plain) && !self.own.iter().any(|own| own == name) {
            self.own.push(name.into());
        }
    }

    fn argument(&mut self, word: &str) {
        if let Some((name, _)) = word.split_once('=') {
            self.sets(name);
        }
        let waiting = self
            .open
            .last_mut()
            .filter(|open| open.kind() == Kind::Case);
        if let Some(open) = waiting.filter(|open| word == "in" && !open.begun()) {
            open.set_begun(true);
            self.expects = Expects::Pattern;
        }
    }

    fn command(&mut self, range: core::ops::Range<usize>, word: &str, whole: bool) {
        if let Some((name, _)) = word.split_once('=') {
            self.sets(name);
            return;
        }
        if !whole {
            self.expects = Expects::Argument;
            return;
        }
        if let Some(kind) = Kind::opened(word) {
            self.at = range.start;
            self.push(kind, word.len());
            self.expects = match word {
                "for" | "select" => Expects::Name,
                "case" => Expects::Argument,
                _ => Expects::Command,
            };
            return;
        }
        if let Some(kind) = Kind::closed(word) {
            self.end(range, kind);
            return;
        }
        match word {
            "then" => self.middle(range, Kind::If, "then"),
            "do" => self.middle(range, Kind::Loop, "do"),
            "else" => self.within(range, "else"),
            "elif" => {
                self.within(range, "elif");
                if let Some(open) = self.open.last_mut() {
                    open.set_begun(false);
                }
            }
            "!" => {}
            "read" => self.expects = Expects::Name,
            _ => self.expects = Expects::Argument,
        }
    }

    fn middle(&mut self, range: core::ops::Range<usize>, kind: Kind, word: &'static str) {
        let open = self.open.last_mut().filter(|open| open.kind() == kind);
        if let Some(open) = open.filter(|open| !open.begun()) {
            open.set_begun(true);
        } else {
            self.wrong(range, Slip::Stray, vec![("word", word)]);
        }
    }

    fn within(&mut self, range: core::ops::Range<usize>, word: &'static str) {
        let open = self.open.last().filter(|open| open.kind() == Kind::If);
        if !open.is_some_and(super::Frame::begun) {
            self.wrong(range, Slip::Stray, vec![("word", word)]);
        }
    }

    fn end(&mut self, range: core::ops::Range<usize>, kind: Kind) {
        let last = self.open.last().cloned();
        let Some(last) = last.filter(|last| last.kind() == kind) else {
            self.close_early(range, kind.end());
            return;
        };
        if let Some(middle) = kind.middle().filter(|_| !last.begun()) {
            let holes = vec![("word", middle), ("before", kind.end())];
            self.wrong(range, Slip::Missing, holes);
            return;
        }
        self.open.pop();
        self.expects = Expects::Command;
    }
}
