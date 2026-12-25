//! Reads YAML as far as it is written: the keys and values with their
//! places, whatever is missing around them. What YAML itself refuses is
//! `serde_yaml`'s to say.

use alloc::{string::ToString, vec::Vec};
use core::ops::Range;

use crate::entry::{Entry, Path, Role, Step};

mod flow;
mod levels;
mod scalar;

use flow::Flow;
use levels::Levels;
use scalar::Scalar;

pub(crate) struct Reader<'a> {
    text: &'a str,
    /// The byte the next line starts at.
    next: usize,
    levels: Levels,
    entries: Vec<Entry>,
    /// The last value is a plain one, which deeper lines go on with.
    going: bool,
}

impl<'a> Reader<'a> {
    /// The keys and values of a text's first document.
    pub(crate) fn read(text: &'a str) -> Vec<Entry> {
        let mut reader = Reader {
            text,
            next: 0,
            levels: Levels::default(),
            entries: Vec::new(),
            going: false,
        };
        while let Some(line) = reader.line() {
            let written = &text[line.clone()];
            if written.starts_with("---") || written.starts_with("...") {
                if reader.entries.is_empty() {
                    continue;
                }
                break;
            }
            reader.content(line);
        }
        reader.entries
    }

    /// The bytes of the next line, without its end.
    fn line(&mut self) -> Option<Range<usize>> {
        let start = self.next;
        let rest = self.text.get(start..).filter(|rest| !rest.is_empty())?;
        let length = rest.find('\n').unwrap_or(rest.len());
        self.next = start + length + 1;
        Some(start..start + rest[..length].trim_end().len())
    }

    /// A line: dashes, then a key, then a value.
    fn content(&mut self, line: Range<usize>) {
        let written = &self.text[line.clone()];
        let mut column = Scalar::blanks(written);
        let bare = &written[column..];
        if bare.is_empty() || bare.starts_with('#') {
            return;
        }
        if self.going && self.levels.is_inside(column) {
            if let Some(entry) = self.entries.last_mut() {
                let more = Scalar::plain(bare);
                entry.go_on(more, line.start + column + more.len());
            }
            return;
        }
        self.going = false;
        while let Some(after) = Scalar::dash(&written[column..]) {
            self.levels.item(column);
            column += after;
        }
        let from = line.start + column;
        if from < line.end {
            self.node(from..line.end, column, line.start);
        }
    }

    /// What begins a line or a list item.
    fn node(&mut self, rest: Range<usize>, column: usize, line: usize) {
        let written = &self.text[rest.clone()];
        let Some(key) = Scalar::key(written) else {
            let path = self.levels.value(column);
            return self.value(rest, &path, Role::Alone, line);
        };
        let name = &written[key.name().clone()];
        let path = self.levels.key(column, name);
        let at = rest.start + key.name().start..rest.start + key.name().end;
        self.push(&path, Role::Key, at, line);
        let from = rest.start + key.after();
        self.value(from..rest.end, &path, Role::Value, line);
    }

    fn push(&mut self, path: &Path, role: Role, range: Range<usize>, line: usize) {
        let before = self.text.get(line..range.start).unwrap_or_default();
        let entry = Entry::build()
            .path(path.clone())
            .role(role)
            .text(self.text[range.clone()].to_string())
            .range(range)
            .column(before.chars().count());
        self.entries.push(entry.done());
    }

    /// A value and where it ends, which can be on a later line.
    fn value(&mut self, rest: Range<usize>, path: &Path, role: Role, line: usize) {
        let written = &self.text[rest.clone()];
        let from = rest.start + Scalar::marks(written);
        let written = &self.text[from..rest.end];
        match written.chars().next() {
            None | Some('#' | '*') => {}
            Some('|' | '>') => self.block(path, line),
            Some('[' | '{') => {
                let mut flow = Flow::new(self.text, from);
                flow.read(path);
                let (end, entries) = flow.done();
                self.entries.extend(entries);
                self.skip_to(end);
            }
            Some(quote @ ('"' | '\'')) => {
                let inside = Scalar::quoted(&self.text[from + 1..], quote);
                self.push(path, role, from + 1..from + 1 + inside, line);
                self.skip_to(from + 1 + inside);
            }
            Some(_) => {
                let length = Scalar::plain(written).len();
                self.push(path, role, from..from + length, line);
                self.going = true;
            }
        }
    }

    /// Goes on with the line after a value that ended on a later one.
    fn skip_to(&mut self, end: usize) {
        while self.next <= end && self.line().is_some() {}
    }

    /// The lines under `|` or `>`: all that stand deeper than their key.
    fn block(&mut self, path: &Path, line: usize) {
        let from = self.next.min(self.text.len());
        let mut end = from;
        loop {
            let start = self.next;
            let Some(line) = self.line() else { break };
            let written = &self.text[line.clone()];
            if !written.is_empty() && !self.levels.is_inside(Scalar::blanks(written)) {
                self.next = start;
                break;
            }
            end = line.end;
        }
        self.push(path, Role::Block, from..end, line);
    }
}

impl Step {
    pub(crate) fn key(name: &str) -> Step {
        Step::Key(name.to_string())
    }
}
