//! What is brought over, and from which kind of site.

use super::Address;
use crate::outside::Answer;
use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What answers at an address. Each has an API of its own but the last.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Site {
    Github,
    Gitlab,
    /// Forgejo and Gitea, whose API is made after GitHub's.
    Forgejo,
    Bitbucket,
    /// Anything git can clone from.
    Git,
}

impl Site {
    /// The kind of a site everybody knows; others are asked.
    #[must_use]
    pub fn known(host: &str) -> Option<Site> {
        match host {
            "github.com" => Some(Site::Github),
            "gitlab.com" => Some(Site::Gitlab),
            "codeberg.org" | "gitea.com" => Some(Site::Forgejo),
            "bitbucket.org" => Some(Site::Bitbucket),
            _ => None,
        }
    }

    /// Whether what a host answered, asked for its version as one of this
    /// kind, shows that it is one. Some tell it only to who signs in.
    #[must_use]
    pub fn is_shown_by(self, answer: &Answer) -> bool {
        let words: Option<Value> = serde_json::from_slice(answer.body()).ok();
        let says = |word: &str| words.as_ref().is_some_and(|words| words[word].is_string());
        match (self, answer.status()) {
            (Site::Gitlab | Site::Forgejo, 200) => says("version"),
            (Site::Gitlab | Site::Forgejo, 401) | (Site::Forgejo, 403) => says("message"),
            _ => false,
        }
    }

    /// What people call the site at `host`.
    #[must_use]
    pub fn called(host: &str) -> &str {
        match host {
            "github.com" => "GitHub",
            "gitlab.com" => "GitLab",
            "codeberg.org" => "Codeberg",
            "bitbucket.org" => "Bitbucket",
            other => other,
        }
    }
}

/// A repository on a site, or a person or group with repositories there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get(host, path), copy(site))]
pub struct Source {
    site: Site,
    host: String,
    path: String,
}

impl Source {
    /// What `address` names on a site of this kind. Only GitLab and plain
    /// git have repositories deeper than `owner/name`; on the others the
    /// rest of a path is a page of the repository.
    #[must_use]
    pub fn new(site: Site, address: &Address) -> Source {
        let parts: Vec<&str> = address.path().split('/').collect();
        let deep = matches!(site, Site::Gitlab | Site::Git);
        let most = if deep { parts.len() } else { 2 };
        let path = parts[..parts.len().min(most)].join("/");
        let path = match site {
            Site::Git => path,
            _ => path
                .strip_suffix(".git")
                .map_or(path.clone(), str::to_owned),
        };
        Source {
            site,
            host: address.host().clone(),
            path,
        }
    }

    /// The repository at `path` of the same site, as its API names it.
    #[must_use]
    pub fn beside(&self, path: &str) -> Option<Source> {
        Some(Source::new(self.site, &Address::new(&self.host, path)?))
    }

    /// Whether host and path are what [`Address`] lets through and the site
    /// is one that can be there.
    #[must_use]
    pub fn is_sound(&self) -> bool {
        let clean = Address::new(&self.host, &self.path)
            .is_some_and(|address| *address.host() == self.host && *address.path() == self.path);
        clean
            && match self.site {
                Site::Github | Site::Bitbucket => Site::known(&self.host) == Some(self.site),
                _ => true,
            }
    }

    /// Whether the path has room for an owner and a name.
    #[must_use]
    pub fn is_deep(&self) -> bool {
        self.path.contains('/')
    }

    /// The last part of the path, without `.git`.
    #[must_use]
    pub fn name(&self) -> &str {
        let last = self.path.rsplit('/').next().unwrap_or("");
        last.strip_suffix(".git").unwrap_or(last)
    }

    /// Where git clones it from.
    #[must_use]
    pub fn clone_url(&self) -> String {
        let end = if self.site == Site::Git { "" } else { ".git" };
        format!("https://{}/{}{end}", self.host, self.path)
    }

    /// The address of `path` of the site's API. Of plain git it is one
    /// below the repository.
    #[must_use]
    pub fn api(&self, path: &str) -> String {
        match self.site {
            Site::Github => format!("https://api.github.com{path}"),
            Site::Gitlab => format!("https://{}/api/v4{path}", self.host),
            Site::Forgejo => format!("https://{}/api/v1{path}", self.host),
            Site::Bitbucket => format!("https://api.bitbucket.org/2.0{path}"),
            Site::Git => format!("https://{}/{}{path}", self.host, self.path),
        }
    }

    /// How the pages name it: `owner/name` on GitHub, with the site else.
    #[must_use]
    pub fn text(&self) -> String {
        match self.site {
            Site::Github => self.path.clone(),
            _ => format!("{}/{}", self.host, self.path),
        }
    }

    /// What the site is called in a [`Source::text`].
    #[must_use]
    pub fn called_in(text: &str) -> &str {
        let host = text.split('/').next().unwrap_or("");
        Site::called(if host.contains('.') {
            host
        } else {
            "github.com"
        })
    }

    /// Somebody of that site, as their name is kept here: `octocat@github`.
    /// No account of the box can be called that, so nobody here is taken
    /// for the author.
    #[must_use]
    pub fn somebody(&self, login: &str) -> String {
        let called = Site::called(&self.host);
        format!("{login}@{}", called.to_ascii_lowercase())
    }
}

#[cfg(test)]
mod tests;
