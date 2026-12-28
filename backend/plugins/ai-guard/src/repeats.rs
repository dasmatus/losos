//! Where a text starts to loop: a sentence said again, or the same few
//! words over and over with no sentence end between them.

use alloc::{string::String, vec::Vec};

/// Sizes the detector works with, in characters or words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Size {
    /// A sentence shorter than this many words may come back ("Yes.").
    SentenceWords,
    /// The shortest run that counts as a loop.
    ShortestPeriod,
    /// The longest run looked for.
    LongestPeriod,
    /// A loop is this many copies of the run back to back.
    Copies,
    /// And covers at least this many characters.
    LoopChars,
}

impl Size {
    fn get(self) -> usize {
        match self {
            Size::SentenceWords | Size::ShortestPeriod => 4,
            Size::LongestPeriod => 160,
            Size::Copies => 3,
            Size::LoopChars => 24,
        }
    }
}

/// Finds where a growing text starts to repeat itself.
#[derive(Debug, Clone, Copy, Default)]
pub struct Repeats;

impl Repeats {
    /// The byte offset to cut `text` at, keeping the first copy, or `None`
    /// while it does not loop. Only finished sentences are compared, so a
    /// text still being written is not cut halfway through a word.
    #[must_use]
    pub fn cut(text: &str) -> Option<usize> {
        let sentence = Repeats::sentence(text);
        let run = Repeats::run(text);
        match (sentence, run) {
            (Some(left), Some(right)) => Some(left.min(right)),
            (left, right) => left.or(right),
        }
    }

    /// The start of the first finished sentence that an earlier one said.
    fn sentence(text: &str) -> Option<usize> {
        let mut seen: Vec<String> = Vec::new();
        let mut start = 0;
        for (at, ch) in text.char_indices() {
            if !matches!(ch, '.' | '!' | '?' | '\n') {
                continue;
            }
            let said = Repeats::words(&text[start..at]);
            if said.split(' ').count() >= Size::SentenceWords.get() {
                if seen.contains(&said) {
                    return Some(Repeats::lead(text, start));
                }
                seen.push(said);
            }
            start = at + ch.len_utf8();
        }
        None
    }

    /// Where a sentence really starts: past the spaces after the last end.
    fn lead(text: &str, start: usize) -> usize {
        start + (text[start..].len() - text[start..].trim_start().len())
    }

    /// A sentence as compared: lower case words, punctuation dropped.
    fn words(sentence: &str) -> String {
        sentence
            .split(|ch: char| !ch.is_alphanumeric() && ch != '\'')
            .filter(|word| !word.is_empty())
            .map(str::to_lowercase)
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// The end of a run of characters said `Copies` times back to back.
    fn run(text: &str) -> Option<usize> {
        let tail: Vec<(usize, char)> = text.char_indices().collect();
        let longest = Size::LongestPeriod
            .get()
            .min(tail.len() / Size::Copies.get());
        for period in Size::ShortestPeriod.get()..=longest {
            if period * Size::Copies.get() < Size::LoopChars.get() {
                continue;
            }
            let mut from = tail.len() - period * Size::Copies.get();
            let looped =
                (from..tail.len() - period).all(|index| tail[index].1 == tail[index + period].1);
            let spoken = tail[from..from + period]
                .iter()
                .any(|(_, ch)| ch.is_alphanumeric());
            if looped && spoken {
                // Back to the first copy, for a text read whole.
                while from >= period
                    && tail[from - period..from]
                        .iter()
                        .zip(&tail[from..from + period])
                        .all(|(left, right)| left.1 == right.1)
                {
                    from -= period;
                }
                return Some(tail[from + period].0);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests;
