//! The configuration repository's settings, from lososd's environment.

use super::{RepoConfig, Upstream};
use losos_state_core::config_repo::RepoSettings;

/// The variables `modules/config-repo.nix` sets.
#[derive(Clone, Copy)]
pub(crate) enum ConfigEnv {
    /// The repository on LosOS Repos, as `owner/name`.
    Repo,
    /// A remote to use as it is.
    RemoteUrl,
    /// Where LosOS Repos listens, and the name an older module gave it.
    ReposUrl,
    GitUrl,
    /// The file with its admin token, and the name an older module gave it.
    ReposTokenFile,
    GitTokenFile,
    /// The published tree's Git URL and branch.
    UpstreamUrl,
    UpstreamBranch,
}

impl ConfigEnv {
    fn name(self) -> &'static str {
        match self {
            Self::Repo => "LOSOS_CONFIG_REPO",
            Self::RemoteUrl => "LOSOS_CONFIG_REMOTE_URL",
            Self::ReposUrl => "LOSOS_REPOS_URL",
            Self::GitUrl => "LOSOS_GIT_URL",
            Self::ReposTokenFile => "LOSOS_REPOS_TOKEN_FILE",
            Self::GitTokenFile => "LOSOS_GIT_TOKEN_FILE",
            Self::UpstreamUrl => "LOSOS_UPSTREAM_URL",
            Self::UpstreamBranch => "LOSOS_UPSTREAM_BRANCH",
        }
    }

    fn value(self) -> Option<String> {
        std::env::var(self.name()).ok()
    }

    /// Where the repository is mirrored to; `None` when the mirror is off
    /// (`losos.configRepo.enable`) and the daemon only commits locally.
    pub(crate) fn repo() -> Option<RepoConfig> {
        RepoConfig::from_settings(
            RepoSettings::build()
                .repo(Self::Repo.value())
                .remote_url(Self::RemoteUrl.value())
                .git_url(Self::ReposUrl.value().or_else(|| Self::GitUrl.value()))
                .token_file(
                    Self::ReposTokenFile
                        .value()
                        .or_else(|| Self::GitTokenFile.value()),
                )
                .done(),
        )
    }

    /// The published tree the box follows; `None` when it follows none
    /// (`losos.configRepo.upstream.enable`).
    pub(crate) fn upstream() -> Option<Upstream> {
        Upstream::from_settings(
            Self::UpstreamUrl.value().as_deref(),
            Self::UpstreamBranch.value().as_deref(),
        )
    }
}
