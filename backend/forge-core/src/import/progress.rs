//! How far an import is, and what stopped it, in words the pages know.

use super::Site;
use crate::outside::Answer;
use alloc::string::String;
use serde::Serialize;

/// What is being brought over, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    /// Another import is running.
    Waiting,
    Code,
    Issues,
    Pulls,
    Comments,
    Checks,
    Done,
    Failed,
}

impl Phase {
    #[must_use]
    pub const fn all() -> [Phase; 8] {
        [
            Phase::Waiting,
            Phase::Code,
            Phase::Issues,
            Phase::Pulls,
            Phase::Comments,
            Phase::Checks,
            Phase::Done,
            Phase::Failed,
        ]
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Phase::Waiting => "waiting",
            Phase::Code => "code",
            Phase::Issues => "issues",
            Phase::Pulls => "pulls",
            Phase::Comments => "comments",
            Phase::Checks => "checks",
            Phase::Done => "done",
            Phase::Failed => "failed",
        }
    }

    #[must_use]
    pub fn parse(word: &str) -> Option<Phase> {
        Self::all().into_iter().find(|phase| phase.as_str() == word)
    }
}

/// An import as the repository's pages show it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get, build)]
pub struct Progress {
    /// As [`super::Source::text`] says it.
    source: String,
    /// What the site is called.
    site: String,
    phase: Phase,
    /// How many issues, pull requests and comments are here.
    count: i64,
    trouble: Option<Trouble>,
}

/// Why an import stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Trouble {
    /// No such repository, or a private one asked for without its token.
    Missing,
    /// The token is wrong or may not read it.
    Token,
    /// GitLab knows the person, but this part of the project is off or not
    /// for them.
    Closed,
    /// The site takes no more questions for now.
    Limit,
    /// The same, for a minute only.
    Busy,
    /// The site did not answer.
    Network,
    /// The box restarted meanwhile.
    Restart,
    /// The box could not keep it.
    Box,
}

impl Trouble {
    /// What an answer of `site`'s API says went wrong, if anything did.
    #[must_use]
    pub fn of(site: Site, answer: &Answer) -> Option<Trouble> {
        match answer.status() {
            200 => None,
            // GitHub says 403 both for a token without the right and for one
            // question too many, and tells them apart in the text.
            403 if answer
                .body()
                .windows(10)
                .any(|part| part.eq_ignore_ascii_case(b"rate limit")) =>
            {
                Some(Trouble::Limit)
            }
            403 if site == Site::Gitlab => Some(Trouble::Closed),
            401 | 403 => Some(Trouble::Token),
            // GitHub says 410 for the issues of a repository without them.
            // GNOME's GitLab says 406 for what it keeps from strangers.
            404 | 406 | 410 => Some(Trouble::Missing),
            // GitLab counts by the minute, GitHub by the hour.
            429 if site == Site::Gitlab => Some(Trouble::Busy),
            429 => Some(Trouble::Limit),
            _ => Some(Trouble::Network),
        }
    }

    /// Whether this says that a list is not there to be read, which leaves
    /// the rest of the repository as good as it was. Somebody without a
    /// token is turned away from GitLab's comments.
    #[must_use]
    pub const fn leaves_the_rest(self, with_token: bool) -> bool {
        match self {
            Trouble::Missing | Trouble::Closed => true,
            Trouble::Token => !with_token,
            _ => false,
        }
    }

    /// How many units of patience to wait before the same question is asked
    /// again, after it failed `times` in a row. `None` is the end: asking
    /// again helps only when no answer came or one will soon.
    #[must_use]
    pub const fn wait(self, times: usize) -> Option<u32> {
        match (self, times) {
            (Trouble::Network, 1) => Some(5),
            (Trouble::Network, 2) => Some(30),
            (Trouble::Network, 3) => Some(120),
            (Trouble::Busy, 1..=3) => Some(60),
            _ => None,
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Trouble::Missing => "missing",
            Trouble::Token | Trouble::Closed => "token",
            Trouble::Limit | Trouble::Busy => "limit",
            Trouble::Network => "network",
            Trouble::Restart => "restart",
            Trouble::Box => "box",
        }
    }

    /// The reason `word` stands for; the box's own when it is none.
    #[must_use]
    pub fn parse(word: &str) -> Trouble {
        [
            Trouble::Missing,
            Trouble::Token,
            Trouble::Limit,
            Trouble::Network,
            Trouble::Restart,
        ]
        .into_iter()
        .find(|trouble| trouble.as_str() == word)
        .unwrap_or(Trouble::Box)
    }
}

#[cfg(test)]
mod tests;
