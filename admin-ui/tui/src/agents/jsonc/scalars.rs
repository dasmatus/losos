//! The strings and numbers of a commented JSON file.

use super::{Node, Parser, Unreadable};
use serde_json::Value;

impl Parser<'_> {
    pub(super) fn string(&mut self) -> Result<String, Unreadable> {
        let start = self.at;
        self.at += 1;
        loop {
            match self.peek() {
                None | Some(b'\n') => return self.fail("a string that never ends"),
                Some(b'\\') => self.at += 2,
                Some(b'"') => {
                    self.at += 1;
                    break;
                }
                Some(_) => self.at += 1,
            }
        }
        serde_json::from_str(&self.text[start..self.at]).or_else(|_| self.fail("a bad string"))
    }

    pub(super) fn scalar(&mut self) -> Result<Node, Unreadable> {
        let start = self.at;
        while matches!(self.peek(), Some(b) if b.is_ascii_alphanumeric() || b"+-.".contains(&b)) {
            self.at += 1;
        }
        match serde_json::from_str::<Value>(&self.text[start..self.at]) {
            Ok(v) if start < self.at => Ok(self.leaf(v, start)),
            _ => self.fail("expected a value"),
        }
    }
}
