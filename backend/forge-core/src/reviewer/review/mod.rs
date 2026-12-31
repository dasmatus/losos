//! One review, start to finish: the box's checks and the model's questions
//! over each file, the model's answers held to what the diff shows, and
//! the review that comes out of it.

// The model is asked three kinds of question ([`Question`]), each short,
// each with a fixed answer shape a 1.5B model keeps to:
//
//   * per piece of a file: which added lines have a bug, as
//     ``L<n>: `<code>` <why and the fix>``, or `LGTM`;
//   * per file: one sentence on what the change does;
//   * once: two sentences on what the whole pull request does.
//
// What it says about a line is kept only when the line is one the pull
// request adds, in the piece it was shown, and the code it quotes is on
// that line. That is what turns most of a small model's invented findings
// into nothing rather than into comments.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::patch::File;

mod finding;
mod limit;
mod outcome;
mod plan;
mod question;
mod sentence;

use finding::Finding;
use limit::Limit;
pub use outcome::{Comment, FileRow, Outcome};
use plan::Plan;
use question::Question;
use sentence::Sentence;

/// Asks the model one question. The real one is the box's Ollama; tests
/// answer from recordings.
pub trait Ask {
    /// Why a question got no answer.
    type Error;

    /// # Errors
    /// When the model could not be asked or did not answer.
    fn ask(&self, system: &str, user: &str, max_tokens: u32) -> Result<String, Self::Error>;
}

/// A review being made.
pub struct Review;

impl Review {
    /// Review the files. `progress(done, total)` is called after each file and
    /// answers whether to go on.
    ///
    /// # Errors
    /// When a question got no answer; the review is not finished then.
    pub fn run<Model: Ask>(
        ask: &Model,
        title: &str,
        files: &[File],
        progress: &mut dyn FnMut(usize, usize) -> bool,
    ) -> Result<Outcome, Model::Error> {
        let (mut rows, todo) = Plan::files(files);
        let total = todo.len();
        let mut comments: Vec<Comment> = Vec::new();
        let mut stopped = !progress(0, total);
        for (done, file) in todo.iter().enumerate() {
            if stopped {
                break;
            }
            let here = Plan::comments(ask, title, file)?;
            comments.extend(here);

            let first = &file.pieces()[0];
            let said = ask.ask(
                &Question::Describe.system(),
                &Question::piece(title, file.path(), first),
                Question::Describe.max_tokens(),
            )?;
            rows[file.row()].set_description(
                Sentence::clean(&said, 160)
                    .unwrap_or_else(|| format!("Changes {} lines.", file.changes())),
            );
            stopped = !progress(done + 1, total);
        }
        if stopped {
            return Ok(Outcome::build()
                .overview(String::new())
                .files(rows)
                .comments(Vec::new())
                .stopped(true)
                .done());
        }
        comments.sort_by_key(|c| !c.from_check());
        comments.truncate(Limit::Comments.value());
        comments.sort_by(|a, b| (a.path(), a.line()).cmp(&(b.path(), b.line())));

        let described: Vec<String> = rows
            .iter()
            .filter(|r| r.reviewed())
            .map(|r| format!("- {}", r.description()))
            .collect();
        // One file: its sentence says it all, and the question is saved.
        let overview = if described.len() < 2 {
            rows.iter()
                .find(|r| r.reviewed())
                .map_or_default(|r| r.description().clone())
        } else {
            let said = ask.ask(
                &Question::Overview.system(),
                &Question::overview(title, &described),
                Question::Overview.max_tokens(),
            )?;
            Sentence::clean(&said, 400).unwrap_or_default()
        };
        Ok(Outcome::build()
            .overview(overview)
            .files(rows)
            .comments(comments)
            .stopped(false)
            .done())
    }
}

#[cfg(test)]
mod tests;
