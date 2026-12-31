//! `losos-hivemind ask <word>...` as one control line, and what counts as
//! a good answer to it.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// The words of one question for the running service.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Question {
    words: Vec<String>,
}

/// How much of a line of words is read, in bytes.
#[derive(Debug, Clone, Copy)]
#[repr(u64)]
enum Longest {
    /// A gateway's list of 64 boxes, whose keys are 5.5 KB of hex each.
    Line = 512 * 1024,
}

impl Question {
    /// The words after `ask`, or `None` when the program was not asked.
    #[must_use]
    pub fn from_args(args: &[String]) -> Option<Self> {
        match args {
            [_, first, words @ ..] if first == "ask" => Some(Self {
                words: words.to_vec(),
            }),
            _ => None,
        }
    }

    /// Whether the words are a lone `-`, so to be read from the input.
    #[must_use]
    pub fn is_on_input(&self) -> bool {
        self.words == ["-"]
    }

    /// The most bytes of the input to read for [`Question::from_line`].
    #[must_use]
    pub fn longest() -> u64 {
        Longest::Line as u64
    }

    /// The words of one line, split by tabs. A line that ends early or was
    /// cut off is no question, and neither is none at all.
    #[must_use]
    pub fn from_line(line: Option<&str>) -> Self {
        let words = line.and_then(|line| line.strip_suffix('\n'));
        let words = words.filter(|words| !words.is_empty());
        Self {
            words: words.map_or_else(Vec::new, |words| {
                words.split('\t').map(Into::into).collect()
            }),
        }
    }

    /// The control line: the words joined by tabs. A word holding a tab or
    /// a line break would split into two, so it is refused.
    #[must_use]
    pub fn line(&self) -> Option<String> {
        let clean = |word: &String| !word.contains(['\t', '\n', '\r']);
        (!self.words.is_empty() && self.words.iter().all(clean))
            .then(|| format!("{}\n", self.words.join("\t")))
    }

    /// Whether the service did what it was asked.
    #[must_use]
    pub fn is_ok(answer: &str) -> bool {
        answer == "ok\n" || answer.starts_with("ok\t")
    }
}

#[cfg(test)]
mod tests;
