//! Which few words of a text show the most of what was asked for.

use crate::passage::Shown;
use crate::words::{Wanted, Word, Words};
use alloc::collections::VecDeque;
use alloc::{vec, vec::Vec};

/// Where what one typed word asks for stands, in words from the start.
pub(crate) struct Match {
    first: usize,
    last: usize,
    wanted: usize,
}

impl Match {
    /// The match that ends with the word `last`, `parts` words long.
    pub(crate) fn ending(last: usize, parts: usize, wanted: usize) -> Self {
        let first = last + 1 - parts;
        Self {
            first,
            last,
            wanted,
        }
    }

    pub(crate) fn first(&self) -> usize {
        self.first
    }

    pub(crate) fn last(&self) -> usize {
        self.last
    }
}

/// The words of a passage, by number: from the first to before the end.
#[derive(Clone, Copy)]
pub(crate) struct Window {
    first: usize,
    end: usize,
}

impl Window {
    pub(crate) fn first(self) -> usize {
        self.first
    }

    pub(crate) fn end(self) -> usize {
        self.end
    }
}

/// Looks for the window that shows the most of what was asked for.
pub(crate) struct Finder<'wanted> {
    wanted: &'wanted [Wanted],
    /// The words that an ask of the most parts can still end on.
    words: VecDeque<Word>,
    longest: usize,
    /// The matches in the last words, by the word they begin with.
    near: VecDeque<Match>,
    found: Vec<bool>,
    best: Option<Window>,
    most: usize,
}

impl<'wanted> Finder<'wanted> {
    pub(crate) fn new(wanted: &'wanted [Wanted]) -> Self {
        Self {
            wanted,
            words: VecDeque::new(),
            longest: wanted.iter().map(Wanted::parts).max().unwrap_or(1),
            near: VecDeque::new(),
            found: vec![false; wanted.len()],
            best: None,
            most: 0,
        }
    }

    /// Take the next word, the one with this number.
    fn take(&mut self, number: usize, word: Word) {
        if self.words.len() == self.longest {
            self.words.pop_front();
        }
        self.words.push_back(word);
        let words = self.words.make_contiguous();
        for (place, ask) in self.wanted.iter().enumerate() {
            if ask.ends(words) {
                self.found[place] = true;
                let found = Match::ending(number, ask.parts(), place);
                let after = |other: &Match| other.first <= found.first;
                let after = self.near.partition_point(after);
                self.near.insert(after, found);
            }
        }
    }

    /// Weigh the windows that `number` more words cannot make better, and
    /// let go of matches that no later window can have.
    fn settle(&mut self, number: usize) {
        let reach = self.longest.max(Shown::Words as usize);
        while let Some(start) = self.near.front() {
            // A match is seen at its last word, and one of a window's last
            // words can be the first of an ask that is not whole yet.
            if start.first + 2 * reach > number {
                return;
            }
            self.weigh();
        }
    }

    /// Weigh the window that begins with the match at the front, and take out
    /// all matches that begin there.
    fn weigh(&mut self) {
        let Some(first) = self.near.front().map(|start| start.first) else {
            return;
        };
        let here = self.near.partition_point(|found| found.first == first);
        let longest = self.near.range(..here).map(|found| found.last + 1).max();
        let end = (first + Shown::Words as usize).max(longest.unwrap_or(first));
        let mut kinds = vec![false; self.wanted.len()];
        let mut last = first;
        for found in &self.near {
            if found.last < end && !kinds[found.wanted] {
                kinds[found.wanted] = true;
                last = last.max(found.last);
            }
        }
        let count = kinds.into_iter().filter(|kind| *kind).count();
        if count > self.most {
            self.most = count;
            self.best = Some(Window {
                first,
                end: last + 1,
            });
        }
        self.near.drain(..here);
    }

    /// The best window, or None when the text lacks one of the words, or is
    /// not read when `late` says so.
    pub(crate) fn best(mut self, text: &str, late: impl Fn() -> bool) -> Option<Window> {
        for (number, word) in Words::of(text).enumerate() {
            if number % 4096 == 4095 && late() {
                return None;
            }
            self.take(number, word);
            self.settle(number);
            if self.most == self.wanted.len() {
                return self.best;
            }
        }
        while !self.near.is_empty() {
            self.weigh();
        }
        self.best.filter(|_| self.found.iter().all(|found| *found))
    }
}
