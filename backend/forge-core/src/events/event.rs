//! One event, and which changes make one.

use crate::paths::CommitId;
use crate::records::Repo;
use alloc::string::{String, ToString};
use losos_states::State;

/// One event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// A ref moved. Deletions are not sent.
    Push {
        owner: String,
        repo: String,
        private: bool,
        r#ref: String,
        before: String,
        after: String,
        pusher: String,
        chat_room: Option<String>,
    },
    /// A pull request was opened, reopened, closed or merged, its head
    /// moved (`synchronize`), or someone reviewed it or wrote in it
    /// (`reviewed`, `commented`).
    PullRequest {
        action: String,
        owner: String,
        repo: String,
        private: bool,
        pr: PullRequest,
        chat_room: Option<String>,
    },
    /// An issue was opened, closed, reopened or written in.
    Issue {
        action: String,
        owner: String,
        repo: String,
        private: bool,
        number: i64,
        /// The issue tracker's key (`LOS-12`), when it has one.
        key: Option<String>,
        title: String,
        /// Who did it.
        author: String,
        chat_room: Option<String>,
    },
    /// A check on a commit finished: `success`, `failure` or `error`.
    Status {
        owner: String,
        repo: String,
        private: bool,
        sha: String,
        context: String,
        state: State,
        description: String,
        chat_room: Option<String>,
    },
}

/// What an event says about a pull request.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, build)]
pub struct PullRequest {
    number: i64,
    title: String,
    /// `refs/heads/fix`.
    head_ref: String,
    head_sha: String,
    /// `refs/heads/main`.
    base_ref: String,
    author: String,
    /// Who did what the event says, when a person did (not a push).
    actor: String,
}

impl Event {
    /// A push moved the ref `name` from `before` to `after`; `None` for a
    /// deletion, which is no event.
    #[must_use]
    pub fn push(repo: &Repo, pusher: &str, name: &str, before: &str, after: &str) -> Option<Event> {
        (after != CommitId::none()).then(|| Event::Push {
            owner: repo.owner().clone(),
            repo: repo.name().clone(),
            private: repo.private(),
            r#ref: name.to_string(),
            before: before.to_string(),
            after: after.to_string(),
            pusher: pusher.to_string(),
            chat_room: repo.chat_room().clone(),
        })
    }

    /// A pull request changed: `action` is opened, reopened, synchronize,
    /// closed or merged.
    #[must_use]
    pub fn pull_request(action: &str, repo: &Repo, pr: PullRequest) -> Event {
        Event::PullRequest {
            action: action.to_string(),
            owner: repo.owner().clone(),
            repo: repo.name().clone(),
            private: repo.private(),
            pr,
            chat_room: repo.chat_room().clone(),
        }
    }

    /// An issue changed: `action` is opened, closed, reopened or commented.
    #[must_use]
    pub fn issue(
        action: &str,
        repo: &Repo,
        number: i64,
        key: Option<&str>,
        title: &str,
        author: &str,
    ) -> Event {
        Event::Issue {
            action: action.to_string(),
            owner: repo.owner().clone(),
            repo: repo.name().clone(),
            private: repo.private(),
            number,
            key: key.map(str::to_string),
            title: title.to_string(),
            author: author.to_string(),
            chat_room: repo.chat_room().clone(),
        }
    }

    /// A check on `sha` reached `state`. Only a finished check is an event:
    /// `pending` says nothing yet.
    #[must_use]
    pub fn status(
        repo: &Repo,
        sha: &str,
        context: &str,
        state: State,
        description: &str,
    ) -> Option<Event> {
        matches!(state, State::Success | State::Failure | State::Error).then(|| Event::Status {
            owner: repo.owner().clone(),
            repo: repo.name().clone(),
            private: repo.private(),
            sha: sha.to_string(),
            context: context.to_string(),
            state,
            description: description.to_string(),
            chat_room: repo.chat_room().clone(),
        })
    }
}

#[cfg(test)]
mod tests;
