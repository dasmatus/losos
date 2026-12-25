//! Files read together, and written together in one transaction.

use super::segment::Writer;
use super::walk::Stamp;
use super::{Patience, Stats};
use losos_db::{params, OptionalExtension, Result, Transaction};
use losos_search_core::words::Words;
use std::collections::HashMap;
use std::time::Instant;

/// What one transaction holds at most, which bounds the memory of a pass.
#[derive(Debug, Clone, Copy)]
enum Most {
    Files = 128,
    TextBytes = 2 << 20,
}

/// A file that is new or changed, and its text if it has any.
pub(super) struct Fresh {
    path: String,
    stamp: Stamp,
    text: Option<String>,
}

impl Fresh {
    pub(super) fn new(path: String, stamp: Stamp, text: Option<String>) -> Self {
        Self { path, stamp, text }
    }
}

/// A word of one file, and how often it stands there.
struct Found {
    word: String,
    file: u32,
    hits: u32,
}

/// Files read and not yet written.
pub(super) struct Batch {
    files: Vec<Fresh>,
    bytes: usize,
    since: Instant,
}

impl Batch {
    pub(super) fn new() -> Self {
        Self {
            files: Vec::new(),
            bytes: 0,
            since: Instant::now(),
        }
    }

    pub(super) fn add(&mut self, file: Fresh) {
        self.bytes += file.text.as_ref().map_or(0, String::len);
        self.files.push(file);
    }

    /// Slow files fill it too, so an interrupted pass loses little work.
    pub(super) fn full(&self) -> bool {
        self.files.len() >= Most::Files as usize
            || self.bytes >= Most::TextBytes as usize
            || self.since.elapsed() >= Patience::Batch.time()
    }

    /// Put the files in the tables, and their words in a segment.
    pub(super) fn write(self, change: &Transaction<'_>, stats: &mut Stats) -> anyhow::Result<()> {
        let mut found = Vec::new();
        let mut with_words = 0;
        for file in self.files {
            Self::drop_text(change, &file.path)?;
            stats.read += 1;
            let mut row = (None, 0);
            if let Some(text) = &file.text {
                let number = Self::keep_text(change, &file.path, text)?;
                let words = Self::count(text, number, &mut found);
                with_words += i64::from(words > 0);
                stats.with_text += 1;
                row = (Some(number), words);
            }
            change
                .prepare_cached(
                    "INSERT OR REPLACE INTO files (path, mtime, size, text, words)
                     VALUES (?1, ?2, ?3, ?4, ?5)",
                )?
                .execute(params![file.path, file.stamp.0, file.stamp.1, row.0, row.1])?;
        }
        if found.is_empty() {
            return Ok(());
        }
        found.sort_unstable_by(|one, other| (&one.word, one.file).cmp(&(&other.word, other.file)));
        let mut writer = Writer::new(change, 0)?;
        for same in found.chunk_by(|one, other| one.word == other.word) {
            let places: Vec<_> = same.iter().map(|one| (one.file, one.hits)).collect();
            writer.add(&same[0].word, &places);
        }
        Ok(writer.finish(change, with_words)?)
    }

    fn keep_text(change: &Transaction<'_>, path: &str, text: &str) -> anyhow::Result<u32> {
        change
            .prepare_cached("INSERT INTO texts (path, text) VALUES (?1, ?2)")?
            .execute(params![path, text])?;
        Ok(u32::try_from(change.last_insert_rowid())?)
    }

    /// Add each word of the text to `found`, and say how many words it has.
    fn count(text: &str, file: u32, found: &mut Vec<Found>) -> u32 {
        let mut counts: HashMap<String, u32> = HashMap::new();
        let mut all = 0;
        for word in Words::of(text) {
            *counts.entry(word.into_plain()).or_default() += 1;
            all += 1;
        }
        found.extend(
            counts
                .into_iter()
                .map(|(word, hits)| Found { word, file, hits }),
        );
        all
    }

    /// Take out the text of the file at `path`, if it had any. Its words stay
    /// in their segments and are passed over from now on.
    pub(super) fn drop_text(change: &Transaction<'_>, path: &str) -> Result<()> {
        let old: Option<Option<i64>> = change
            .prepare_cached("SELECT text FROM files WHERE path = ?1")?
            .query_row([path], |row| row.get(0))
            .optional()?;
        if let Some(text) = old.flatten() {
            change
                .prepare_cached("DELETE FROM texts WHERE id = ?1")?
                .execute([text])?;
        }
        Ok(())
    }
}
