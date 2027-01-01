//! The questions every site's API answers, in its own words.

use super::{Site, Source, Whose};
use crate::github::Page;
use alloc::format;
use alloc::string::String;

/// Something an API can be asked about a [`Source`].
pub trait Asked {
    /// The path below the site's API.
    fn path(&self, source: &Source) -> String;
}

/// What is there, before anything is brought over.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Question {
    /// The repository.
    About,
    /// The person or group of that name.
    Owner,
    /// GitLab lists the people of a name instead.
    People,
    /// Whoever the token belongs to.
    Me,
    /// The version of the site's own software.
    Version,
    /// A page of somebody's repositories.
    Theirs(Whose, usize),
}

impl Question {
    /// A path as one part of another, the way GitLab wants it.
    #[must_use]
    pub fn one_part(path: &str) -> String {
        path.replace('/', "%2F")
    }

    fn theirs(source: &Source, whose: Whose, page: usize) -> String {
        let (path, most) = (source.path(), Page::length());
        match (source.site(), whose) {
            (Site::Gitlab, Whose::Number(id)) => {
                format!("/users/{id}/projects?order_by=id&sort=asc&per_page={most}&page={page}")
            }
            (Site::Gitlab, _) => format!(
                "/groups/{}/projects?include_subgroups=true&with_shared=false&order_by=id&sort=asc&per_page={most}&page={page}",
                Self::one_part(path)
            ),
            (Site::Bitbucket, _) => {
                format!("/repositories/{path}?sort=created_on&pagelen={most}&page={page}")
            }
            // Its people and organisations are found in one place.
            (Site::Forgejo, _) => format!("/users/{path}/repos?limit=50&page={page}"),
            (_, Whose::Mine) => {
                format!("/user/repos?affiliation=owner&per_page={most}&page={page}")
            }
            (_, Whose::Group) => format!("/orgs/{path}/repos?per_page={most}&page={page}"),
            (_, _) => format!("/users/{path}/repos?per_page={most}&page={page}"),
        }
    }
}

impl Asked for Question {
    fn path(&self, source: &Source) -> String {
        let (site, path) = (source.site(), source.path());
        match (self, site) {
            (Question::About, Site::Gitlab) => format!("/projects/{}", Self::one_part(path)),
            (Question::About, Site::Bitbucket) => format!("/repositories/{path}"),
            (Question::About, Site::Git) => "/info/refs?service=git-upload-pack".into(),
            (Question::About, _) => format!("/repos/{path}"),
            (Question::Owner, Site::Gitlab) => {
                format!("/groups/{}?with_projects=false", Self::one_part(path))
            }
            (Question::Owner, Site::Bitbucket) => format!("/workspaces/{path}"),
            (Question::Owner, _) => format!("/users/{path}"),
            (Question::People, _) => format!("/users?username={path}"),
            (Question::Me, _) => "/user".into(),
            (Question::Version, _) => "/version".into(),
            (Question::Theirs(whose, page), _) => Self::theirs(source, *whose, *page),
        }
    }
}

#[cfg(test)]
mod tests;
