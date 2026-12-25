//! Sending a review.

use super::{Field, Refusal, ShownLines};
use crate::git::FileDiff;
use crate::records::{Issue, NewLineComment, ReviewState, Side};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde::Deserialize;

/// A comment on one line of the diff.
#[derive(Debug, Clone, Deserialize)]
pub struct NewLine {
    path: String,
    line: i64,
    #[serde(default = "NewLine::new_side")]
    side: String,
    body: String,
}

/// What a reviewer sends.
#[derive(Debug, Clone, Deserialize, losos_fields::Fields)]
#[fields(get(body, comments), set(commit_id), build)]
pub struct NewReview {
    /// `APPROVE`, `REQUEST_CHANGES` or `COMMENT`, GitHub's words.
    event: String,
    #[serde(default)]
    body: String,
    /// The head the reviewer looked at; the current one when left out.
    #[serde(default)]
    commit_id: Option<String>,
    #[serde(default)]
    comments: Vec<NewLine>,
}

impl NewLine {
    fn new_side() -> String {
        "new".to_string()
    }

    fn checked(&self, files: &[FileDiff]) -> Result<NewLineComment, Refusal> {
        let side = Side::parse(&self.side)
            .ok_or_else(|| Refusal::bad(format!("\"{}\" is not old or new.", self.side)))?;
        Field::LineComment.filled(&self.body)?;
        if !ShownLines::new(files).hold(&self.path, side, self.line) {
            return Err(Refusal::bad(format!(
                "Line {} of {} is not in the diff.",
                self.line, self.path
            )));
        }
        Ok(NewLineComment::build()
            .path(self.path.clone())
            .line(self.line)
            .side(side)
            .body(self.body.clone())
            .done())
    }
}

impl NewReview {
    fn verdict(&self) -> Result<ReviewState, Refusal> {
        match self.event.as_str() {
            "APPROVE" => Ok(ReviewState::Approved),
            "REQUEST_CHANGES" => Ok(ReviewState::ChangesRequested),
            "COMMENT" => Ok(ReviewState::Commented),
            other => Err(Refusal::bad(format!(
                "\"{other}\" is not APPROVE, REQUEST_CHANGES or COMMENT."
            ))),
        }
    }

    /// The verdict `login` may give on `pull` with this review.
    ///
    /// # Errors
    /// Why the review is not taken.
    pub fn check(&self, pull: &Issue, login: &str) -> Result<ReviewState, Refusal> {
        let verdict = self.verdict()?;
        if verdict != ReviewState::Commented && login == *pull.poster() {
            return Err(Refusal::bad(
                "You cannot approve or ask for changes on your own pull request; comment instead.",
            ));
        }
        if self.body.trim().is_empty() && self.comments.is_empty() {
            match verdict {
                ReviewState::Approved => {}
                ReviewState::ChangesRequested => {
                    return Err(Refusal::bad("Say what should change."))
                }
                ReviewState::Commented => {
                    return Err(Refusal::bad("A review of only comments needs a comment."))
                }
            }
        }
        if pull.closed() {
            return Err(Refusal::closed());
        }
        Field::Review.fits(&self.body)?;
        Ok(verdict)
    }

    /// Whether the reviewer looked at `head`, the commit they judge.
    ///
    /// # Errors
    /// That the branch moved on meanwhile.
    pub fn saw(&self, head: &str) -> Result<(), Refusal> {
        if self.commit_id.as_deref().is_some_and(|seen| seen != head) {
            return Err(Refusal::conflict(
                "New commits were pushed while you reviewed. Look at them, then send the review.",
            ));
        }
        Ok(())
    }

    /// The line comments as they are kept, each on a line `files` shows.
    ///
    /// # Errors
    /// What is wrong with the first that is not.
    pub fn lines(&self, files: &[FileDiff]) -> Result<Vec<NewLineComment>, Refusal> {
        self.comments
            .iter()
            .map(|line| line.checked(files))
            .collect()
    }
}
