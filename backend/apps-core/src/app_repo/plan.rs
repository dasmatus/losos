//! What one sync of an app's repository does.
//!
//! The box pushes each save, and takes back a push from a clone that moves
//! the branch ahead once it passes the checks a save goes through. A push
//! the checks refuse leaves the app as it was.

use alloc::string::{String, ToString};

/// The step that brings the box and LosOS Repos together.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Plan {
    /// LosOS Repos has this version, or a newer one the box already took.
    Nothing,
    /// LosOS Repos is behind the box, or has nothing yet: push.
    Push,
    /// A clone pushed ahead of the box: check the new version and take it.
    Take(String),
    /// Both moved since they last agreed. Reported, never touched.
    Diverged,
}

impl Plan {
    /// Decide from the two heads and whether one contains the other.
    /// `remote_is_ahead`: the local head is an ancestor of the remote one;
    /// `local_is_ahead`: the other way round.
    #[must_use]
    pub fn of(
        local: &str,
        remote: Option<&str>,
        remote_is_ahead: bool,
        local_is_ahead: bool,
    ) -> Self {
        match remote {
            None => Self::Push,
            Some(head) if head == local => Self::Nothing,
            Some(head) if remote_is_ahead => Self::Take(head.to_string()),
            Some(_) if local_is_ahead => Self::Push,
            Some(_) => Self::Diverged,
        }
    }
}
