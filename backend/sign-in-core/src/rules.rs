//! Who may pass, from the two marks lososd keeps in the people file
//! (`login`): the same rules Authelia's access control had.
//! A person in `losos-locked` keeps the admin pages (to fix their account)
//! but not LosOS Cloud, LosOS Repos, its wikis or the knowledge bases. A
//! person in `losos-two-factor` needs a session that passed a second step.

use super::request_path::RequestPath;
use alloc::string::String;
use losos_people_core::group::Group;

/// How far a session got at sign-in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// A password.
    OneFactor,
    /// A password and an authenticator app or a passkey.
    TwoFactor,
}

impl Level {
    /// The number Authelia's `state` answer uses for this level.
    #[must_use]
    pub fn number(self) -> u8 {
        match self {
            Self::OneFactor => 1,
            Self::TwoFactor => 2,
        }
    }

    /// The level stored as [`Level::number`], if it is one.
    #[must_use]
    pub fn from_number(number: i64) -> Option<Level> {
        match number {
            1 => Some(Self::OneFactor),
            2 => Some(Self::TwoFactor),
            _ => None,
        }
    }
}

/// The answer nginx gets about one request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    /// 200: pass, naming the person.
    Allow,
    /// 401: sign in (again, or a second step).
    SignIn,
    /// 403: signed in, but a rule keeps this person out of this path.
    Deny,
}

/// The paths a locked person may not open: the apps that hold people's
/// files and repositories.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppPath {
    /// LosOS Cloud.
    Cloud,
    /// LosOS Cloud's knowledge bases.
    KnowledgeBases,
    /// LosOS Repos.
    Repos,
    /// LosOS Repos' old prefix, still routed.
    Git,
    /// LosOS Repos' wikis, each read as a site.
    Wiki,
}

impl AppPath {
    /// Every app path.
    #[must_use]
    pub fn all() -> [AppPath; 5] {
        [
            Self::Cloud,
            Self::KnowledgeBases,
            Self::Repos,
            Self::Git,
            Self::Wiki,
        ]
    }

    /// The first path segment.
    #[must_use]
    pub fn segment(self) -> &'static str {
        match self {
            Self::Cloud => "cloud",
            Self::KnowledgeBases => "kb",
            Self::Repos => "repos",
            Self::Git => "git",
            Self::Wiki => "wiki",
        }
    }

    /// Whether `path` is under one of the apps once nginx has normalised
    /// it, so `//cloud/` and `/%63loud/` count as `/cloud/`.
    #[must_use]
    pub fn holds(path: &str) -> bool {
        if !path.starts_with('/') {
            return false;
        }
        let asked = RequestPath::of(path);
        Self::all()
            .iter()
            .any(|app| app.segment() == asked.first_segment())
    }
}

impl Decision {
    /// Decide for a person with `groups` and a session at `level` asking
    /// for `path`.
    #[must_use]
    pub fn of(groups: &[String], level: Level, path: &str) -> Decision {
        if Group::TwoFactor.is_in(groups) && level < Level::TwoFactor {
            return Self::SignIn;
        }
        if Group::Locked.is_in(groups) && AppPath::holds(path) {
            return Self::Deny;
        }
        Self::Allow
    }
}

#[cfg(test)]
mod tests;
