//! The files whose text is in the index now. Segments also name files that
//! are gone, and their numbers are never given out again.

use losos_db::{Connection, Result};

/// A file with text, how many words it has, and whether a merge met it.
struct File {
    number: u32,
    words: u32,
    met: bool,
}

pub(super) struct Live {
    /// By number, lowest first.
    files: Vec<File>,
}

impl Live {
    pub(super) fn load(tables: &Connection) -> Result<Self> {
        let mut files: Vec<File> = tables
            .prepare("SELECT text, words FROM files WHERE text IS NOT NULL")?
            .query_map([], |row| {
                Ok(File {
                    number: row.get(0)?,
                    words: row.get(1)?,
                    met: false,
                })
            })?
            .collect::<Result<_>>()?;
        files.sort_unstable_by_key(|file| file.number);
        Ok(Self { files })
    }

    fn place(&self, number: u32) -> Option<usize> {
        self.files
            .binary_search_by_key(&number, |file| file.number)
            .ok()
    }

    /// How many words the file has, None when it is gone.
    pub(super) fn words(&self, number: u32) -> Option<u32> {
        self.place(number).map(|place| self.files[place].words)
    }

    pub(super) fn count(&self) -> usize {
        self.files.len()
    }

    pub(super) fn all_words(&self) -> u64 {
        self.files.iter().map(|file| u64::from(file.words)).sum()
    }

    /// How many files have at least one word.
    pub(super) fn with_words(&self) -> i64 {
        self.files
            .iter()
            .map(|file| i64::from(file.words > 0))
            .sum()
    }

    /// Whether the file is there still, remembering that it was asked for.
    pub(super) fn meet(&mut self, number: u32) -> bool {
        let place = self.place(number);
        if let Some(place) = place {
            self.files[place].met = true;
        }
        place.is_some()
    }

    /// How many files [`Live::meet`] was asked for.
    pub(super) fn met(&self) -> i64 {
        self.files.iter().map(|file| i64::from(file.met)).sum()
    }
}
