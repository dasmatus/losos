//! The table of segments, and where in one a word begins.

use super::Size;
use losos_db::{Connection, Result};

/// A row of the table of segments.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Segment {
    id: i64,
    level: i64,
    files: i64,
    blocks: i64,
}

impl Segment {
    pub(crate) fn id(&self) -> i64 {
        self.id
    }

    pub(crate) fn level(&self) -> i64 {
        self.level
    }

    /// How many files with words it was made of.
    pub(crate) fn files(&self) -> i64 {
        self.files
    }

    pub(crate) fn blocks(&self) -> i64 {
        self.blocks
    }

    /// The segments that searches read, oldest first.
    pub(crate) fn all(tables: &Connection) -> Result<Vec<Self>> {
        tables
            .prepare("SELECT id, level, files, blocks FROM segment WHERE ready = 1 ORDER BY id")?
            .query_map([], |row| {
                Ok(Self {
                    id: row.get(0)?,
                    level: row.get(1)?,
                    files: row.get(2)?,
                    blocks: row.get(3)?,
                })
            })?
            .collect()
    }

    /// The key of a block. The blocks of a segment lie side by side.
    pub(crate) fn key(segment: i64, number: i64) -> i64 {
        (segment << Size::Number as u32) | number
    }

    /// The first block that can hold `word`: the last that begins before it.
    pub(crate) fn block_of(&self, tables: &Connection, word: &str) -> Result<i64> {
        let mut first = tables.prepare_cached("SELECT first FROM block WHERE id = ?1")?;
        let (mut low, mut high) = (0, self.blocks);
        while low < high {
            let middle = i64::midpoint(low, high);
            let begins: String = first.query_row([Self::key(self.id, middle)], |row| row.get(0))?;
            if begins.as_str() < word {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        Ok((low - 1).max(0))
    }
}
