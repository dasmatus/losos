//! Finding the project folders that T3 Code names on an agent's input. It
//! starts Codex and `OpenCode` in no folder and tells them the project later.

use alloc::string::String;
use alloc::vec::Vec;

use crate::{Agent, FilePath, Limit};

/// Reads an agent's input for the folders it is told to work in: `cwd` in
/// Codex's JSON, `directory` in `OpenCode`'s, and `OpenCode`'s query and
/// header of that name. Text a person typed cannot pass for one: inside of
/// JSON its quotes and line ends are escaped.
#[derive(Debug)]
pub struct FolderScan {
    agent: Agent,
    tail: Vec<u8>,
    /// Whether `tail` still begins where the input does.
    first: bool,
}

impl FolderScan {
    /// For the input of `agent`.
    #[must_use]
    pub fn new(agent: Agent) -> Self {
        Self {
            agent,
            tail: Vec::new(),
            first: true,
        }
    }

    /// The folders named in `bytes`, and in what the last call ended with.
    pub fn read(&mut self, bytes: &[u8]) -> Vec<FilePath> {
        self.tail.extend_from_slice(bytes);
        let mut found = Vec::new();
        let mut keep = self.tail.len().saturating_sub(32);
        for at in 0..self.tail.len() {
            let text = &self.tail[at..];
            let ahead = self.tail[..at].ends_with(b"\r\n") || (at == 0 && self.first);
            match self.folder(text, ahead) {
                Some(Named::Folder(folder)) => found.extend(FilePath::new(folder)),
                Some(Named::Cut) => keep = keep.min(at),
                None => {}
            }
        }
        // A name without an end is none.
        if self.tail.len() - keep > Limit::Line.bytes() {
            keep = self.tail.len();
        }
        // The line end before a header stays with it.
        let done = keep.saturating_sub(2);
        self.tail.drain(..done);
        self.first &= done == 0;
        found
    }

    fn folder(&self, text: &[u8], line: bool) -> Option<Named> {
        match self.agent {
            Agent::Claude => None,
            Agent::Codex => Named::json(text, b"\"cwd\":"),
            Agent::Opencode => Named::json(text, b"\"directory\":")
                .or_else(|| line.then(|| Named::header(text)).flatten())
                .or_else(|| line.then(|| Named::query(text)).flatten()),
        }
    }
}

/// What stands at one place of the input.
enum Named {
    /// A folder.
    Folder(String),
    /// The start of one.
    Cut,
}

impl Named {
    fn json(text: &[u8], key: &[u8]) -> Option<Self> {
        let value = text.strip_prefix(key)?;
        let Some(quoted) = value.trim_ascii_start().strip_prefix(b"\"") else {
            return value.trim_ascii_start().is_empty().then_some(Self::Cut);
        };
        let mut escaped = false;
        let end = quoted.iter().position(|byte| {
            let end = *byte == b'"' && !escaped;
            escaped = *byte == b'\\' && !escaped;
            end
        });
        let Some(end) = end else {
            return Some(Self::Cut);
        };
        let whole = [b"\"", &quoted[..=end]].concat();
        serde_json::from_slice(&whole).ok().map(Self::Folder)
    }

    fn header(text: &[u8]) -> Option<Self> {
        let name = b"x-opencode-directory:";
        let (start, value) = text.split_at_checked(name.len())?;
        if !start.eq_ignore_ascii_case(name) {
            return None;
        }
        Some(Self::line(value).map_or(Self::Cut, |value| {
            Self::Folder(Self::decoded(value.trim_ascii()))
        }))
    }

    fn query(text: &[u8]) -> Option<Self> {
        if !text.starts_with(b"GET /") && !text.starts_with(b"HEAD /") {
            return None;
        }
        let Some(line) = Self::line(text) else {
            return Some(Self::Cut);
        };
        let target = line.split(|byte| *byte == b' ').nth(1)?;
        let query = target.split(|byte| *byte == b'?').nth(1)?;
        query
            .split(|byte| *byte == b'&')
            .find_map(|pair| pair.strip_prefix(b"directory="))
            .map(|value| Self::Folder(Self::decoded(value)))
    }

    fn line(text: &[u8]) -> Option<&[u8]> {
        let end = text.windows(2).position(|pair| pair == b"\r\n")?;
        Some(&text[..end])
    }

    /// Without the percent signs of a URL.
    fn decoded(value: &[u8]) -> String {
        let mut bytes = Vec::new();
        let mut rest = value;
        while let Some((first, after)) = rest.split_first() {
            let hex = after
                .get(..2)
                .and_then(|hex| core::str::from_utf8(hex).ok())
                .and_then(|hex| u8::from_str_radix(hex, 16).ok());
            match (first, hex) {
                (b'%', Some(byte)) => {
                    bytes.push(byte);
                    rest = &after[2..];
                }
                (first, _) => {
                    bytes.push(*first);
                    rest = after;
                }
            }
        }
        String::from_utf8_lossy(&bytes).into_owned()
    }
}
