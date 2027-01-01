//! A pull request. Bitbucket names commits by the start of their ids and
//! keeps none for git to fetch, so the ids come from what was cloned.

use crate::github::{Home, Person, Pull, Reviewed, Tip};
use crate::import::Moment;
use alloc::string::String;
use alloc::vec::Vec;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub(super) struct User {
    nickname: Option<String>,
    display_name: Option<String>,
}

impl User {
    pub(super) fn person(user: Option<User>) -> Option<Person> {
        let user = user?;
        user.nickname.or(user.display_name).map(Person::new)
    }
}

#[derive(Debug, Clone, Deserialize)]
struct End {
    branch: Named,
    commit: Option<Hash>,
    /// Null once a fork is deleted.
    repository: Option<Place>,
}

#[derive(Debug, Clone, Deserialize)]
struct Named {
    name: String,
}

#[derive(Debug, Clone, Deserialize)]
struct Hash {
    hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
struct Place {
    full_name: String,
}

#[derive(Debug, Clone, Deserialize)]
struct Participant {
    user: Option<User>,
    state: Option<String>,
    #[serde(default, deserialize_with = "Moment::read_any")]
    participated_on: Option<String>,
}

#[derive(Debug, Clone, Deserialize, losos_fields::Fields)]
#[fields(get(id, comment_count))]
pub struct Request {
    id: i64,
    title: String,
    description: Option<String>,
    state: String,
    author: Option<User>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    comment_count: i64,
    source: End,
    destination: End,
    merge_commit: Option<Hash>,
    #[serde(default)]
    participants: Vec<Participant>,
    #[serde(deserialize_with = "Moment::read")]
    created_on: String,
    #[serde(deserialize_with = "Moment::read")]
    updated_on: String,
}

/// The whole ids of the commits it is about, as far as they are here.
#[derive(Debug, Clone, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, new)]
pub struct Ends {
    head: String,
    base: String,
    merge: Option<String>,
}

impl Request {
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.state == "OPEN"
    }

    /// Whether its commits are in another repository, which is not brought
    /// over.
    #[must_use]
    pub fn is_from_a_fork(&self) -> bool {
        self.source.repository != self.destination.repository
    }

    /// The starts of the ids of its newest commit, of the one its target
    /// was at, and of the one it was merged as.
    #[must_use]
    pub fn commits(&self) -> [Option<&str>; 3] {
        [
            self.source.commit.as_ref().map(|one| one.hash.as_str()),
            self.destination
                .commit
                .as_ref()
                .map(|one| one.hash.as_str()),
            self.merge_commit.as_ref().map(|one| one.hash.as_str()),
        ]
    }

    /// The verdicts on it, of `commit`.
    #[must_use]
    pub fn reviews(&self, commit: &str) -> Vec<Reviewed> {
        let review = |one: &Participant| {
            let state = one.state.as_deref()?;
            let at = one.participated_on.clone();
            Some(
                Reviewed::build()
                    .id(0)
                    .body(None)
                    .user(User::person(one.user.clone()))
                    .state(state.into())
                    .submitted_at(Some(at.unwrap_or_else(|| self.updated_on.clone())))
                    .commit_id(Some(commit.into()))
                    .comments_count(0)
                    .done(),
            )
        };
        self.participants.iter().filter_map(review).collect()
    }

    /// As GitHub would list it.
    #[must_use]
    pub fn pull(self, ends: Ends) -> Pull {
        let open = self.is_open();
        let merged = self.state == "MERGED";
        let ended = self.updated_on.clone();
        let home = |ours: bool| Some(Home::new(i64::from(!ours)));
        let tip = |branch: String, sha: String, repo| {
            Tip::build().branch(branch).sha(sha).repo(repo).done()
        };
        let ours = !self.is_from_a_fork();
        Pull::build()
            .number(self.id)
            .title(self.title)
            .body(self.description)
            .user(User::person(self.author))
            .labels(Vec::new())
            .draft(self.draft)
            .state(if open { "open" } else { "closed" }.into())
            .created_at(self.created_on)
            .updated_at(self.updated_on)
            .closed_at((!open).then(|| ended.clone()))
            .merged_at(merged.then_some(ended))
            .merge_commit_sha(ends.merge)
            .head(tip(self.source.branch.name, ends.head, home(ours)))
            .base(tip(self.destination.branch.name, ends.base, home(true)))
            .merge_base(None)
            .review_comments(0)
            .done()
    }
}

#[cfg(test)]
mod tests;
