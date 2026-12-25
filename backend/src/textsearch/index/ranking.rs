//! Which files match best: BM25, the measure SQLite's FTS5 sorts by.

use super::segment::{Reader, Segment};
use super::{live::Live, Patience};
use losos_db::Connection;
use losos_search_core::words::Wanted;
use std::collections::HashMap;
use std::time::Instant;

/// BM25's two settings, in hundredths, as FTS5 has them.
#[derive(Debug, Clone, Copy)]
enum Weight {
    Repeats = 120,
    Length = 75,
}

impl Weight {
    fn share(self) -> f64 {
        f64::from(self as u8) / 100.0
    }
}

/// The words one part of a typed word stands for.
#[derive(Clone, Copy)]
enum Pick<'typed> {
    Whole(&'typed str),
    Beginning(&'typed str),
}

impl<'typed> Pick<'typed> {
    fn typed(self) -> &'typed str {
        match self {
            Self::Whole(typed) | Self::Beginning(typed) => typed,
        }
    }

    fn takes(self, word: &str) -> bool {
        match self {
            Self::Whole(typed) => word == typed,
            Self::Beginning(typed) => word.starts_with(typed),
        }
    }
}

/// The files that have every word looked up so far, with their scores.
pub(super) struct Ranking<'db> {
    tables: &'db Connection,
    segments: Vec<Segment>,
    live: Live,
    started: Instant,
    scores: Option<HashMap<u32, f64>>,
}

impl<'db> Ranking<'db> {
    /// The files that have all of `wanted`, best first, and whether there was
    /// time to look up every word.
    pub(super) fn best(
        tables: &'db Connection,
        wanted: &[Wanted],
        started: Instant,
    ) -> anyhow::Result<(Vec<u32>, bool)> {
        let mut ranking = Self {
            tables,
            segments: Segment::all(tables)?,
            live: Live::load(tables)?,
            started,
            scores: None,
        };
        let mut whole = true;
        for ask in wanted {
            for word in ask.whole() {
                whole = whole && ranking.keep(Pick::Whole(word))?;
            }
            whole = whole && ranking.keep(Pick::Beginning(ask.beginning()))?;
        }
        let mut sorted: Vec<(u32, f64)> = ranking.scores.unwrap_or_default().into_iter().collect();
        sorted.sort_by(|one, other| other.1.total_cmp(&one.1).then(one.0.cmp(&other.0)));
        Ok((sorted.into_iter().map(|(file, _)| file).collect(), whole))
    }

    /// Keep the files with a word that `pick` takes, and add to their scores.
    /// False when the time was up, and the files are those found until then.
    fn keep(&mut self, pick: Pick<'_>) -> anyhow::Result<bool> {
        let (hits, whole) = self.hits(pick)?;
        let hits: Vec<(u32, u32, u32)> = hits
            .into_iter()
            .filter_map(|(file, hits)| Some((file, hits, self.live.words(file)?)))
            .collect();
        // A word most files have says nothing, but must not count against one.
        let files = Self::real(self.live.count() as u64);
        let having = Self::real(hits.len() as u64);
        let rare = ((files - having + 0.5) / (having + 0.5)).ln();
        let rare = if rare > 0.0 { rare } else { 1e-6 };
        let usual_length = Self::real(self.live.all_words()) / files.max(1.0);
        let before = self.scores.take();
        let scores = hits.into_iter().filter_map(|(file, hits, words)| {
            let so_far = match &before {
                Some(scores) => *scores.get(&file)?,
                None => 0.0,
            };
            let weight = Self::weight(hits, f64::from(words) / usual_length);
            Some((file, so_far + rare * weight))
        });
        self.scores = Some(scores.collect());
        Ok(whole)
    }

    /// How often the words that `pick` takes stand in each file, live or gone.
    fn hits(&self, pick: Pick<'_>) -> anyhow::Result<(HashMap<u32, u32>, bool)> {
        let mut hits: HashMap<u32, u32> = HashMap::new();
        for segment in &self.segments {
            let mut reader = Reader::from(self.tables, *segment, pick.typed())?;
            while let Some(entry) = reader.advance(self.tables)? {
                if pick.takes(entry.word()) {
                    for (file, times) in entry.into_parts().1 {
                        *hits.entry(file).or_default() += times;
                    }
                } else if entry.word() > pick.typed() {
                    break;
                }
                if self.started.elapsed() > Patience::Ranking.time() {
                    return Ok((hits, false));
                }
            }
        }
        Ok((hits, true))
    }

    fn real(count: u64) -> f64 {
        let half = |bits: u64| f64::from(u32::try_from(bits).unwrap_or(u32::MAX));
        half(count >> 32) * 2_f64.powi(32) + half(count & u64::from(u32::MAX))
    }

    /// More for a file that repeats the word, less for one that is `length`
    /// times as long as usual.
    fn weight(hits: u32, length: f64) -> f64 {
        let hits = f64::from(hits);
        let share = Weight::Length.share();
        let repeats = Weight::Repeats.share();
        hits * (repeats + 1.0) / (hits + repeats * (1.0 - share + share * length))
    }
}
