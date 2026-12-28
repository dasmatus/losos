//! Where in a file each of its words stands.

use alloc::{string::String, vec::Vec};

use super::token::{Sign, Token};

/// What a word is in its place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Role {
    /// The name of a field.
    Name,
    /// The value of the field last named, or of a list.
    Value,
}

/// An object or a list that is not closed yet.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(path), copy(number), build)]
pub(super) struct Level {
    /// The names on the way to it, with `*` for a place in a list.
    path: String,
    /// Counts the objects and lists of a file, to tell two of a path apart.
    number: usize,
    list: bool,
    /// The field being written.
    name: Option<String>,
    valued: bool,
}

/// Walks a file's words from the start, as far as asked.
#[derive(Debug, Default)]
pub(super) struct Reader {
    levels: Vec<Level>,
    met: usize,
}

impl Reader {
    /// What the next word is, before it is taken.
    pub(super) fn role(&self) -> Role {
        match self.levels.last() {
            Some(level) if !level.list && !level.valued => Role::Name,
            _ => Role::Value,
        }
    }

    pub(super) fn level(&self) -> Option<&Level> {
        self.levels.last()
    }

    /// The path of a value that stood here.
    pub(super) fn value_path(&self) -> String {
        let Some(level) = self.levels.last() else {
            return String::new();
        };
        let name = level.name.as_deref().unwrap_or_default();
        let step = if level.list { "*" } else { name };
        alloc::format!("{}/{step}", level.path)
    }

    pub(super) fn take(&mut self, token: &Token, text: &str) {
        match token.sign() {
            Sign::Open | Sign::ListOpen => {
                self.met += 1;
                let level = Level::build()
                    .path(self.value_path())
                    .number(self.met)
                    .list(token.sign() == Sign::ListOpen)
                    .name(None)
                    .valued(false)
                    .done();
                self.levels.push(level);
            }
            Sign::Close | Sign::ListClose => {
                self.levels.pop();
            }
            Sign::Colon => self.edit(|level| level.valued = true),
            Sign::Comma => self.edit(|level| {
                level.valued = false;
                level.name = None;
            }),
            Sign::Text | Sign::OpenText if self.role() == Role::Name => {
                let name = text.get(token.inside()).unwrap_or_default();
                self.edit(|level| level.name = Some(name.into()));
            }
            Sign::Text | Sign::OpenText | Sign::Word => {}
        }
    }

    fn edit(&mut self, change: impl FnOnce(&mut Level)) {
        if let Some(level) = self.levels.last_mut() {
            change(level);
        }
    }
}
