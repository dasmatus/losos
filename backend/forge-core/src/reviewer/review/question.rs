//! What the model is asked, word for word.

use alloc::format;
use alloc::string::String;

use losos_ai_guard::Writing;

use crate::reviewer::patch::{FileKind, Piece};

/// The three questions of a review.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Question {
    /// Which added lines of a piece have a bug.
    Find,
    /// What the change to one file does.
    Describe,
    /// What the whole pull request does.
    Overview,
}

impl Question {
    /// The system prompt, with the rule on wording where the answer is prose.
    /// `Find` goes without: its answer is a fixed shape about code, and the
    /// small model reported bugs in correct lines once the rule was there.
    pub(super) fn system(self) -> String {
        match self {
            Question::Find => String::from(self.instructions()),
            Question::Describe | Question::Overview => Writing::with(self.instructions()),
        }
    }

    /// What the model is told it is and how it is to answer.
    fn instructions(self) -> &'static str {
        match self {
            Question::Find => {
                "\
You are a careful code reviewer. You see one file of a pull request. Every line starts with its line number. \"+\" marks a line the pull request adds; \"-\" marks a removed line; other lines are unchanged context.

Report only real bugs in the \"+\" lines: wrong logic, off-by-one, crashes, injection, path traversal, unquoted shell variables, values used before they exist. Do not report style, naming, comments, tests or missing documentation. Do not describe what the code does. Most changes have no bug.

Write each bug on its own line, at most three, exactly like this:
L<line number>: `<the exact code on that line that is wrong>` <why it is wrong and the fix, one sentence>

Example:
L42: `for i in 0..=len {` reads one item past the end; use `0..len`.

If there is no bug, write only:
LGTM"
            }
            Question::Describe => {
                "\
You describe one file's changes in a pull request for a reviewer. Every line starts with its line number. \"+\" marks a line the pull request adds, \"-\" a removed line, the rest is unchanged context.
Answer with one sentence of at most 20 words saying what the change does, starting with a verb (for example \"Adds\", \"Fixes\", \"Moves\"). Do not name the file. No code, no line numbers, no judgement."
            }
            Question::Overview => {
                "\
You write the overview of a pull request for its reviewers, from its title and a one-line description of each changed file.
Answer with at most two plain sentences on what the pull request does as a whole. No lists, no headings, no judgement, no file names."
            }
        }
    }

    /// The longest answer, in tokens.
    pub(super) fn max_tokens(self) -> u32 {
        match self {
            Question::Find => 300,
            Question::Describe => 60,
            Question::Overview => 90,
        }
    }

    /// The question about one piece.
    // It does not say what the checks found: told that a line already has a
    // comment, 7B answered LGTM for the whole piece, bugs on other lines
    // included. A finding on a line a check took is dropped afterwards.
    pub(super) fn piece(title: &str, path: &str, piece: &Piece) -> String {
        format!(
            "Pull request: {title}\nFile: {path} ({})\n\n{}",
            FileKind::language(path),
            piece.render()
        )
    }

    /// The question about the whole pull request, from its files' sentences.
    pub(super) fn overview(title: &str, described: &[String]) -> String {
        format!("Title: {title}\n\nFiles:\n{}", described.join("\n"))
    }
}

#[cfg(test)]
mod tests;
