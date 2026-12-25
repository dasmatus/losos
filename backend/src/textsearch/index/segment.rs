//! The words of some files, written once and never changed. A segment is
//! blocks of [`Entry`]s in the order of the words. What is deleted or changed
//! stays in it, unused, until [`super::merge`] writes it anew without.

use losos_db::{params, Connection, Result};
use losos_search_core::entry::{Entries, Entry, Place};

/// How entries are packed.
#[derive(Debug, Clone, Copy)]
enum Size {
    /// A block is written once it has this many bytes.
    Block = 16 << 10,
    /// Files in one entry; a word with more gets several.
    Places = 2048,
    /// Bits for the number of a block in its key, under its segment's.
    Number = 32,
}

/// A row of the table of segments.
#[derive(Debug, Clone, Copy)]
pub(super) struct Segment {
    pub(super) id: i64,
    pub(super) level: i64,
    pub(super) files: i64,
    blocks: i64,
}

impl Segment {
    /// The segments that searches read, oldest first.
    pub(super) fn all(tables: &Connection) -> Result<Vec<Self>> {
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
    pub(super) fn key(segment: i64, number: i64) -> i64 {
        (segment << Size::Number as u32) | number
    }

    /// The first block that can hold `word`: the last that begins before it.
    fn block_of(&self, tables: &Connection, word: &str) -> Result<i64> {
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

/// Reads a segment's entries in order, holding one block at a time.
pub(super) struct Reader {
    segment: Segment,
    number: i64,
    entries: Entries,
}

impl Reader {
    pub(super) fn whole(segment: Segment) -> Self {
        Self {
            segment,
            number: 0,
            entries: Entries::default(),
        }
    }

    /// Reads from `word` on, or from a little before it.
    pub(super) fn from(tables: &Connection, segment: Segment, word: &str) -> Result<Self> {
        Ok(Self {
            number: segment.block_of(tables, word)?,
            ..Self::whole(segment)
        })
    }

    pub(super) fn advance(&mut self, tables: &Connection) -> anyhow::Result<Option<Entry>> {
        loop {
            if let Some(entry) = self.entries.advance()? {
                return Ok(Some(entry));
            }
            if self.number == self.segment.blocks {
                return Ok(None);
            }
            let bytes: Vec<u8> = tables
                .prepare_cached("SELECT entries FROM block WHERE id = ?1")?
                .query_row([Segment::key(self.segment.id, self.number)], |row| {
                    row.get(0)
                })?;
            self.entries = Entries::of(bytes);
            self.number += 1;
        }
    }
}

/// A finished block that is not in the table yet.
struct Block {
    first: String,
    entries: Vec<u8>,
}

/// Packs entries, given in the order of their words, into a new segment.
pub(super) struct Writer {
    segment: i64,
    written: i64,
    open: Block,
    done: Vec<Block>,
}

impl Writer {
    /// A segment that no search reads before [`Writer::finish`].
    pub(super) fn new(tables: &Connection, level: i64) -> Result<Self> {
        tables.execute(
            "INSERT INTO segment (level, ready, files, blocks) VALUES (?1, 0, 0, 0)",
            [level],
        )?;
        Ok(Self {
            segment: tables.last_insert_rowid(),
            written: 0,
            open: Self::empty(),
            done: Vec::new(),
        })
    }

    fn empty() -> Block {
        Block {
            first: String::new(),
            entries: Vec::new(),
        }
    }

    pub(super) fn add(&mut self, word: &str, places: &[Place]) {
        for some in places.chunks(Size::Places as usize) {
            if self.open.entries.is_empty() {
                self.open.first = word.to_string();
            }
            Entry::write(&mut self.open.entries, word, some);
            if self.open.entries.len() >= Size::Block as usize {
                self.close();
            }
        }
    }

    fn close(&mut self) {
        if !self.open.entries.is_empty() {
            self.done
                .push(std::mem::replace(&mut self.open, Self::empty()));
        }
    }

    /// How many blocks wait for [`Writer::save`].
    pub(super) fn waiting(&self) -> usize {
        self.done.len()
    }

    /// Put the finished blocks in the table.
    pub(super) fn save(&mut self, tables: &Connection) -> Result<()> {
        let mut add =
            tables.prepare_cached("INSERT INTO block (id, first, entries) VALUES (?1, ?2, ?3)")?;
        for block in self.done.drain(..) {
            let key = Segment::key(self.segment, self.written);
            add.execute(params![key, block.first, block.entries])?;
            self.written += 1;
        }
        Ok(())
    }

    /// Put the rest in the table. Searches read the segment, which has the
    /// words of `files` files, once the transaction is done.
    pub(super) fn finish(mut self, tables: &Connection, files: i64) -> Result<()> {
        self.close();
        self.save(tables)?;
        let ready = "UPDATE segment SET ready = 1, files = ?1, blocks = ?2 WHERE id = ?3";
        tables
            .execute(ready, params![files, self.written, self.segment])
            .map(std::mem::drop)
    }
}

#[cfg(test)]
mod tests;
