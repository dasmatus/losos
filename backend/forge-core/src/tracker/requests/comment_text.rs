//! What someone says on an issue.

use crate::access::Refusal;
use alloc::string::String;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct CommentText {
    body: String,
}

impl CommentText {
    #[must_use]
    pub fn body(&self) -> &str {
        &self.body
    }

    fn is_blank(&self) -> bool {
        self.body.trim().is_empty()
    }

    /// Whether it can be a new comment.
    ///
    /// # Errors
    /// When it is empty or over 100,000 bytes.
    pub fn check_new(&self) -> Result<(), Refusal> {
        if self.is_blank() {
            return Err(Refusal::bad("Write something first."));
        }
        if self.body.len() > 100_000 {
            return Err(Refusal::bad("The comment is too long."));
        }
        Ok(())
    }

    /// Whether it can take the place of a comment.
    ///
    /// # Errors
    /// When it is empty.
    pub fn check_edit(&self) -> Result<(), Refusal> {
        if self.is_blank() {
            return Err(Refusal::bad("A comment cannot be empty."));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
