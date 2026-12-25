//! Many segments made one, so that a search has few to read and the words of
//! files that are gone go too. It is done in small transactions: the new
//! segment counts only once it is whole, and an unfinished one is swept up.

use super::live::Live;
use super::segment::{Reader, Segment, Writer};
use super::Index;
use losos_db::{params, Result};
use losos_search_core::entry::Entry;

/// When and how much to merge.
#[derive(Debug, Clone, Copy)]
enum Merge {
    /// Segments of one level before they become one of the next.
    Segments = 8,
    /// Blocks written or deleted in one transaction, a megabyte.
    Blocks = 64,
    /// One file gone for so many left is enough to write all words anew.
    Gone = 4,
}

/// The next entry of each segment that is being merged.
struct Heads {
    readers: Vec<Reader>,
    heads: Vec<Option<Entry>>,
}

impl Heads {
    fn of(index: &Index, segments: &[Segment]) -> anyhow::Result<Self> {
        let mut readers: Vec<Reader> = segments.iter().copied().map(Reader::whole).collect();
        let heads = readers
            .iter_mut()
            .map(|reader| reader.advance(&index.tables))
            .collect::<anyhow::Result<_>>()?;
        Ok(Self { readers, heads })
    }

    /// The first word that is left, and where all segments have it.
    fn advance(&mut self, index: &Index) -> anyhow::Result<Option<Entry>> {
        let words = self.heads.iter().flatten().map(Entry::word);
        let Some(word) = words.min().map(String::from) else {
            return Ok(None);
        };
        let mut places = Vec::new();
        for (head, reader) in self.heads.iter_mut().zip(&mut self.readers) {
            while let Some(entry) = head.take_if(|entry| entry.word() == word) {
                places.extend(entry.into_parts().1);
                *head = reader.advance(&index.tables)?;
            }
        }
        places.sort_unstable();
        Ok(Some(Entry::new(word, places)))
    }
}

impl Index {
    /// Merge each level that has enough segments.
    pub(super) fn merge_full_levels(&mut self) -> anyhow::Result<()> {
        let mut level = 0;
        loop {
            let mut all = Segment::all(&self.tables)?;
            if all.iter().all(|segment| segment.level() < level) {
                return Ok(());
            }
            all.retain(|segment| segment.level() == level);
            if all.len() >= Merge::Segments as usize {
                self.merge(&all, level + 1)?;
            }
            level += 1;
        }
    }

    /// Write all words anew when many of them are of files that are gone.
    pub(super) fn merge_if_many_gone(&mut self) -> anyhow::Result<()> {
        let all = Segment::all(&self.tables)?;
        let had: i64 = all.iter().map(Segment::files).sum();
        let left = Live::load(&self.tables)?.with_words();
        if (had - left).saturating_mul(Merge::Gone as i64) <= left {
            return Ok(());
        }
        let level = all.iter().map(Segment::level).max();
        self.merge(&all, level.unwrap_or(0))
    }

    fn merge(&mut self, segments: &[Segment], level: i64) -> anyhow::Result<()> {
        let mut live = Live::load(&self.tables)?;
        let mut heads = Heads::of(self, segments)?;
        let mut writer = Writer::new(&self.tables, level)?;
        while let Some(entry) = heads.advance(self)? {
            let (word, mut places) = entry.into_parts();
            places.retain(|(file, _)| live.meet(*file));
            writer.add(&word, &places);
            if writer.waiting() >= Merge::Blocks as usize {
                let change = self.change()?;
                writer.save(&change)?;
                change.commit()?;
            }
        }
        let change = self.change()?;
        // With no file left it stays unfinished, and is swept up with the rest.
        if live.met() > 0 {
            writer.finish(&change, live.met())?;
        }
        let mut old = change.prepare("UPDATE segment SET ready = 0 WHERE id = ?1")?;
        for segment in segments {
            old.execute([segment.id()])?;
        }
        drop(old);
        change.commit()?;
        Ok(self.sweep()?)
    }

    /// Delete the segments that were merged, or left unfinished when a pass
    /// was interrupted.
    pub(super) fn sweep(&mut self) -> Result<()> {
        let unused: Vec<i64> = self
            .tables
            .prepare("SELECT id FROM segment WHERE ready = 0")?
            .query_map([], |row| row.get(0))?
            .collect::<Result<_>>()?;
        for segment in unused {
            let last: Option<i64> = self.tables.query_row(
                "SELECT max(id) FROM block WHERE id >= ?1 AND id < ?2",
                [Segment::key(segment, 0), Segment::key(segment + 1, 0)],
                |row| row.get(0),
            )?;
            let mut from = Segment::key(segment, 0);
            while last.is_some_and(|last| from <= last) {
                let to = from + Merge::Blocks as i64;
                let change = self.change()?;
                change.execute(
                    "DELETE FROM block WHERE id >= ?1 AND id < ?2",
                    params![from, to],
                )?;
                change.commit()?;
                from = to;
            }
            self.tables
                .execute("DELETE FROM segment WHERE id = ?1", [segment])?;
        }
        Ok(())
    }
}
