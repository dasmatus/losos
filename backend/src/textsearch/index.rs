//! The cloud index: the text of the owner's files, a table of the words in
//! it, and what each file looked like when it was read.
//!
//! [`Index::sync`] is incremental: only a file whose size or modification
//! time changed is read. A file without text is recorded too, so it is not
//! opened again until it changes. A pass writes in small transactions, so a
//! search sees progress and an interrupted pass loses little: the files read
//! last, or a merge, which starts anew.
//!
//! The words are in blocks that are written once and merged later, as FTS5
//! keeps them, so a change writes a few pages and not one for every word.
//! Turso's own full-text index is not used: it gives every beginning of a
//! word the same score, and a search reads all of it into memory.

mod batch;
mod live;
mod merge;
mod pass;
mod ranking;
mod schema;
mod segment;
mod walk;

use super::{Answer, CloudHit, Marks};
use anyhow::Context;
use losos_db::{Connection, Open};
use losos_search_core::{passage::Passage, words::Wanted};
use ranking::Ranking;
use schema::Schema;
use std::path::Path;
use std::time::{Duration, Instant};

/// How long, in seconds.
#[derive(Debug, Clone, Copy)]
enum Patience {
    /// Opening, and a statement, while another process writes.
    Lock = 2,
    /// Looking up in which files the words are.
    Ranking = 3,
    /// A search, until it stops reading the files it found. lososd waits 6.
    Search = 4,
    /// Reading files in a pass before what they say is written.
    Batch = 10,
}

impl Patience {
    fn time(self) -> Duration {
        Duration::from_secs(self as u64)
    }
}

pub struct Index {
    tables: Connection,
}

/// What a pass did, for the journal.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct Stats {
    seen: usize,
    read: usize,
    with_text: usize,
    removed: usize,
}

impl Index {
    /// Open the index for writing, creating it, or making one of another
    /// version again.
    /// # Errors
    /// When the index cannot be opened or made.
    pub fn open(path: &Path) -> anyhow::Result<Self> {
        let index = Self::at(path)?;
        index.tables.pragma_update("synchronous", "NORMAL")?;
        if !Schema::fits(&index.tables)? {
            Schema::make(&index.tables)?;
        }
        Ok(index)
    }

    /// Open an existing index to search it; `None` when there is none yet.
    /// # Errors
    /// When the index exists but cannot be opened.
    pub fn open_existing(path: &Path) -> anyhow::Result<Option<Self>> {
        if !path.exists() {
            return Ok(None);
        }
        let index = Self::at(path)?;
        Ok(Schema::fits(&index.tables)?.then_some(index))
    }

    /// Searches read while a pass writes, each in its own process.
    fn at(path: &Path) -> anyhow::Result<Self> {
        let tables = Open::new()
            .shared()
            .wait(Patience::Lock.time())
            .at(path)
            .with_context(|| format!("opening {}", path.display()))?;
        Ok(Self { tables })
    }

    /// The files whose text has every one of `terms`, as the beginnings of
    /// words, best match first.
    /// # Errors
    /// When the index cannot be read.
    pub fn search(&self, terms: &[String], limit: usize) -> anyhow::Result<Answer<CloudHit>> {
        // One transaction, so that a merge does not take a segment away.
        self.tables.execute_batch("BEGIN")?;
        let answer = self.look(terms, limit);
        let ended = self.tables.execute_batch("ROLLBACK");
        let answer = answer?;
        ended?;
        Ok(answer)
    }

    fn look(&self, terms: &[String], limit: usize) -> anyhow::Result<Answer<CloudHit>> {
        let started = Instant::now();
        let until = started + Patience::Search.time();
        let wanted = Wanted::from_terms(terms);
        let (files, whole) = Ranking::best(&self.tables, &wanted, started)?;
        let complete = "SELECT value FROM meta WHERE key = 'complete'";
        let mut answer = Answer {
            hits: Vec::new(),
            partial: !whole || !self.tables.prepare(complete)?.exists([])?,
        };
        let mut text = self
            .tables
            .prepare("SELECT path, text FROM texts WHERE id = ?1")?;
        for file in files {
            if answer.hits.len() == limit {
                break;
            }
            let (path, text): (String, String) =
                text.query_row([file], |row| Ok((row.get(0)?, row.get(1)?)))?;
            // The words of `tax_due` may stand apart in the file.
            if let Some(passage) = Passage::find(&text, &wanted, || Instant::now() > until) {
                answer.hits.push(CloudHit {
                    path,
                    snippet: Marks::split_marked(&Self::squash(&passage.marked())),
                });
            }
            if Instant::now() > until {
                answer.partial = true;
                break;
            }
        }
        Ok(answer)
    }

    /// Line breaks and runs of spaces in a snippet as one space.
    fn squash(text: &str) -> String {
        text.split_whitespace().collect::<Vec<_>>().join(" ")
    }
}

#[cfg(test)]
mod tests;
