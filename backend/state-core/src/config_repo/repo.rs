//! Where the configuration repository is mirrored to.

use super::RepoDefault;
use alloc::format;
use alloc::string::{String, ToString};

/// The mirror's settings as the box's modules write them, each `None` when
/// it is unset.
#[derive(Debug, Clone, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(with, build)]
pub struct RepoSettings {
    /// The repository on LosOS Repos, as `owner/name`.
    repo: Option<String>,
    /// A remote to use as it is, with no LosOS Repos in front of it.
    remote_url: Option<String>,
    /// Where LosOS Repos listens.
    git_url: Option<String>,
    /// The file that holds its admin token.
    token_file: Option<String>,
}

/// Where the configuration repository lives.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(owner, name, git_url, token_file), with(remote_url), build)]
pub struct RepoConfig {
    /// The account that owns the repository.
    owner: String,
    /// The repository's name.
    name: String,
    /// LosOS Repos's origin.
    git_url: String,
    /// The file that holds LosOS Repos's admin token.
    token_file: String,
    /// A remote to use as it is, with no LosOS Repos in front of it. The VM
    /// test points this at a bare repository on disk; an owner who wants
    /// their configuration mirrored elsewhere could too.
    remote_url: Option<String>,
}

impl RepoConfig {
    /// `None` when neither a repository nor a remote is set: the mirror is
    /// off, and the box still commits locally.
    #[must_use]
    pub fn from_settings(settings: RepoSettings) -> Option<Self> {
        let remote_url = settings.remote_url.filter(|url| !url.trim().is_empty());
        let named = settings
            .repo
            .as_deref()
            .and_then(|repo| repo.split_once('/'))
            .filter(|(owner, name)| !owner.is_empty() && !name.is_empty());
        let (owner, name) = match named {
            Some(pair) => pair,
            None if remote_url.is_some() => ("local", "losos-config"),
            None => return None,
        };
        let or = |given: Option<String>, default: RepoDefault| {
            given.unwrap_or_else(|| default.as_str().to_string())
        };
        Some(RepoConfig {
            owner: owner.to_string(),
            name: name.to_string(),
            git_url: or(settings.git_url, RepoDefault::GitUrl),
            token_file: or(settings.token_file, RepoDefault::TokenFile),
            remote_url,
        })
    }

    /// Whether LosOS Repos is in the picture at all, or the remote is used
    /// as is.
    #[must_use]
    pub fn via_server(&self) -> bool {
        self.remote_url.is_none()
    }

    /// The URL Git fetches from and pushes to. No credentials in it: those
    /// come from the credential store the daemon writes beside its state.
    #[must_use]
    pub fn remote(&self) -> String {
        self.remote_url
            .clone()
            .unwrap_or_else(|| format!("{}/{}/{}.git", self.git_url, self.owner, self.name))
    }

    /// The repository's page on the box, relative to the front vhost.
    #[must_use]
    pub fn page_url(&self) -> String {
        format!("/repos/{}/{}", self.owner, self.name)
    }
}
