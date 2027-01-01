//! What a person may do to someone's pull request.

use super::Refusal;
use crate::records::{Issue, LineComment, Permission};

/// The person asking, and what they may do in the repository.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(new)]
pub struct Rights<'a> {
    login: &'a str,
    permission: Permission,
}

impl Rights<'_> {
    fn pushes_or_wrote(&self, poster: &str) -> bool {
        self.login == poster || self.permission >= Permission::Write
    }

    /// Change its texts, its base, or close it.
    ///
    /// # Errors
    /// That it is neither theirs nor may they push.
    pub fn edit(&self, pull: &Issue) -> Result<(), Refusal> {
        if self.pushes_or_wrote(pull.poster()) {
            return Ok(());
        }
        Err(Refusal::forbidden(
            "Only its author and people who may push can change a pull request.",
        ))
    }

    /// Close it in favour of another. Pushing is not enough: it takes its
    /// author, or a code owner of what it changes (`owns`) who may push.
    #[must_use]
    pub fn replace(&self, pull: &Issue, owns: bool) -> bool {
        let author = self.login == *pull.poster() && self.permission >= Permission::Read;
        author || (owns && self.permission >= Permission::Write)
    }

    /// Ask someone to review it.
    ///
    /// # Errors
    /// That it is neither theirs nor may they push.
    pub fn ask_reviews(&self, pull: &Issue) -> Result<(), Refusal> {
        if self.pushes_or_wrote(pull.poster()) {
            return Ok(());
        }
        Err(Refusal::forbidden(
            "Only its author and people who may push can ask for reviews.",
        ))
    }

    /// Take back the request made to `reviewer`, who may do so too.
    ///
    /// # Errors
    /// That they are none of those.
    pub fn drop_request(&self, pull: &Issue, reviewer: &str) -> Result<(), Refusal> {
        if self.pushes_or_wrote(pull.poster()) || self.login.eq_ignore_ascii_case(reviewer) {
            return Ok(());
        }
        Err(Refusal::forbidden(
            "Only its author and people who may push can take back a request.",
        ))
    }

    /// Resolve a thread of line comments, or open it again.
    ///
    /// # Errors
    /// That neither the pull request nor the comment is theirs, nor may
    /// they push.
    pub fn resolve(&self, pull: &Issue, comment: &LineComment) -> Result<(), Refusal> {
        if self.pushes_or_wrote(pull.poster()) || self.login == *comment.poster() {
            return Ok(());
        }
        Err(Refusal::forbidden(
            "Only the pull request's author, the comment's and people who may push can resolve it.",
        ))
    }

    /// Change the words of a comment of `poster`'s.
    ///
    /// # Errors
    /// That someone else wrote them.
    pub fn edit_words(&self, poster: &str) -> Result<(), Refusal> {
        if self.login == poster {
            return Ok(());
        }
        Err(Refusal::forbidden(
            "Only the person who wrote a comment can change it.",
        ))
    }

    /// Take away a comment of `poster`'s.
    ///
    /// # Errors
    /// That it is neither theirs nor do they run the repository.
    pub fn delete_words(&self, poster: &str) -> Result<(), Refusal> {
        if self.login == poster || self.permission >= Permission::Admin {
            return Ok(());
        }
        Err(Refusal::forbidden(
            "Only the person who wrote a comment and administrators can delete it.",
        ))
    }

    /// Put labels on it, or give it to someone.
    ///
    /// # Errors
    /// That they may not push.
    pub fn sort(&self) -> Result<(), Refusal> {
        if self.permission >= Permission::Write {
            return Ok(());
        }
        Err(Refusal::forbidden(
            "Only people who may push can change labels and assignees.",
        ))
    }

    /// Nobody else merges.
    #[must_use]
    pub fn cannot_merge() -> Refusal {
        Refusal::forbidden("Only people who may push can merge.")
    }
}
