//! The fixed names of the configuration repository.

use alloc::format;
use alloc::string::{String, ToString};

/// What holds when the box's settings say nothing else.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepoDefault {
    /// Where the flake the box rebuilds from lives.
    ConfigDir,
    /// LosOS Repos's loopback listener for callers with a token
    /// (`modules/repos.nix`).
    GitUrl,
    /// The admin token, written by `losos-repos` on its first start.
    TokenFile,
    /// What a fresh configuration repository is described as.
    Description,
}

impl RepoDefault {
    /// The path, the URL or the text.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            RepoDefault::ConfigDir => "/etc/nixos",
            RepoDefault::GitUrl => "http://127.0.0.1:3000",
            RepoDefault::TokenFile => "/var/lib/losos-repos/admin-token",
            RepoDefault::Description => "This box's NixOS configuration. LosOS commits every change here; push to this branch and the box picks it up.",
        }
    }
}

/// What every repository of an owner's app starts with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppRepo {
    /// The branch it keeps its versions on.
    Branch,
    /// What a fresh one on LosOS Repos is described as.
    Description,
}

impl AppRepo {
    /// The branch or the text.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            AppRepo::Branch => "main",
            AppRepo::Description => "An app of yours on this LosOS box. Push a change to app.jsx and the box checks it and runs it.",
        }
    }
}

/// Who the box is to Git.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Identity {
    /// The user name a push carries beside the admin token. Any name would
    /// do; this one reads well in a log.
    PushUser,
    /// The name on the box's commits.
    CommitterName,
    /// The address on the box's commits.
    CommitterEmail,
}

impl Identity {
    /// The name or the address.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Identity::PushUser | Identity::CommitterName => "losos",
            Identity::CommitterEmail => "lososd@localhost",
        }
    }

    /// The options that make a `git` command commit as the box.
    #[must_use]
    pub fn git_options() -> [String; 4] {
        [
            "-c".to_string(),
            format!("user.name={}", Identity::CommitterName.as_str()),
            "-c".to_string(),
            format!("user.email={}", Identity::CommitterEmail.as_str()),
        ]
    }
}

/// The files the box writes itself. A follow keeps the box's copy of each;
/// everything else comes from the published tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoxFile {
    /// The installer's: drives, firmware mode and unlock mode.
    InstallTarget,
    /// The settings an Apply writes.
    Overrides,
}

impl BoxFile {
    /// Every one of them.
    #[must_use]
    pub fn all() -> [BoxFile; 2] {
        [BoxFile::InstallTarget, BoxFile::Overrides]
    }

    /// The path in the repository.
    #[must_use]
    pub fn path(self) -> &'static str {
        match self {
            BoxFile::InstallTarget => "modules/install-target.nix",
            BoxFile::Overrides => "modules/overrides.nix",
        }
    }
}
