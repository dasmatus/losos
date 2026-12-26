//! The mappings and lists a line stands in, by how far it is indented.

use alloc::vec::Vec;

use crate::entry::{Path, Step};

/// An open mapping or list.
struct Level {
    column: usize,
    /// How many items a list has; none for a mapping.
    items: Option<usize>,
    path: Path,
    /// Its last key or item.
    last: Path,
}

#[derive(Default)]
pub(super) struct Levels {
    open: Vec<Level>,
}

impl Levels {
    /// Closes every level deeper than a column.
    fn close(&mut self, column: usize) {
        while self.open.last().is_some_and(|level| level.column > column) {
            self.open.pop();
        }
    }

    /// The place something at a new column stands in.
    fn below(&self) -> Path {
        self.open.last().map_or_default(|level| level.last.clone())
    }

    /// A list item at a column.
    pub(super) fn item(&mut self, column: usize) {
        self.close(column);
        let same = self.open.last().filter(|level| level.column == column);
        if same.is_none_or(|level| level.items.is_none()) {
            // A list may stand in the same column as its key.
            let path = self.below();
            self.open.push(Level {
                column,
                items: Some(0),
                last: path.clone(),
                path,
            });
        }
        let Some(level) = self.open.last_mut() else {
            return;
        };
        let count = level.items.get_or_insert(0);
        level.last.clone_from(&level.path);
        level.last.push(Step::Item(*count));
        *count += 1;
    }

    /// The path of a value at a column.
    pub(super) fn value(&mut self, column: usize) -> Path {
        self.close(column);
        if self
            .open
            .last()
            .is_some_and(|level| level.column == column && level.items.is_some())
        {
            self.open.pop();
        }
        match self.open.last() {
            Some(level) if level.column == column => level.path.clone(),
            _ => self.below(),
        }
    }

    /// The path of a key at a column.
    pub(super) fn key(&mut self, column: usize, name: &str) -> Path {
        let place = self.value(column);
        let mut last = place.clone();
        last.push(Step::key(name));
        match self.open.last_mut() {
            Some(level) if level.column == column => level.last.clone_from(&last),
            _ => self.open.push(Level {
                column,
                items: None,
                path: place,
                last: last.clone(),
            }),
        }
        last
    }

    /// Whether a column is deeper than the innermost level.
    pub(super) fn is_inside(&self, column: usize) -> bool {
        self.open.last().is_none_or(|level| column > level.column)
    }
}
