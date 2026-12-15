//! Who may pass, from the two marks lososd keeps in the people file
//! ([`crate::login`]): the same rules Authelia's access control had.
//!
//! A person in `losos-locked` keeps the admin pages (to fix their account)
//! but not LosOS Cloud or LosOS Repos. A person in `losos-two-factor` needs
//! a session that passed a second step.

use crate::people::{LOCKED, TWO_FACTOR};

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

/// The paths a locked person may not open: LosOS Cloud and LosOS Repos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppPath {
    /// LosOS Cloud.
    Cloud,
    /// LosOS Cloud's addresses for apps set up against Nextcloud.
    Nextcloud,
    /// LosOS Repos' old prefix, still routed.
    Git,
}

impl AppPath {
    /// Every app path.
    #[must_use]
    pub fn all() -> [AppPath; 3] {
        [Self::Cloud, Self::Nextcloud, Self::Git]
    }

    /// The first path segment.
    #[must_use]
    pub fn segment(self) -> &'static str {
        match self {
            Self::Cloud => "cloud",
            Self::Nextcloud => "nextcloud",
            Self::Git => "git",
        }
    }

    /// Whether `path` is under one of the apps.
    #[must_use]
    pub fn holds(path: &str) -> bool {
        let Some(rest) = path.strip_prefix('/') else {
            return false;
        };
        Self::all().iter().any(|app| {
            rest.strip_prefix(app.segment())
                .is_some_and(|tail| tail.is_empty() || tail.starts_with(['/', '?']))
        })
    }
}

impl Decision {
    /// Decide for a person with `groups` and a session at `level` asking
    /// for `path`.
    #[must_use]
    pub fn of(groups: &[String], level: Level, path: &str) -> Decision {
        let marked = |mark: &str| groups.iter().any(|g| g == mark);
        if marked(TWO_FACTOR) && level < Level::TwoFactor {
            return Self::SignIn;
        }
        if marked(LOCKED) && AppPath::holds(path) {
            return Self::Deny;
        }
        Self::Allow
    }
}

#[cfg(test)]
mod tests {
    use super::{AppPath, Decision, Level};

    fn groups(names: &[&str]) -> Vec<String> {
        names.iter().map(|n| (*n).to_owned()).collect()
    }

    #[test]
    fn app_paths_match_like_the_old_rule() {
        for path in ["/cloud", "/cloud/", "/git?x", "/nextcloud/remote.php"] {
            assert!(AppPath::holds(path), "{path}");
        }
        for path in ["/", "/cloudy", "/api/cloud", "cloud", "/settings"] {
            assert!(!AppPath::holds(path), "{path}");
        }
    }

    #[test]
    fn a_locked_person_keeps_the_admin_pages_only() {
        let locked = groups(&["losos-locked"]);
        assert_eq!(
            Decision::of(&locked, Level::OneFactor, "/settings/account"),
            Decision::Allow
        );
        assert_eq!(
            Decision::of(&locked, Level::OneFactor, "/cloud/"),
            Decision::Deny
        );
    }

    #[test]
    fn a_second_factor_person_needs_a_second_step() {
        let two = groups(&["losos-two-factor"]);
        assert_eq!(Decision::of(&two, Level::OneFactor, "/"), Decision::SignIn);
        assert_eq!(Decision::of(&two, Level::TwoFactor, "/"), Decision::Allow);
        assert_eq!(
            Decision::of(&groups(&[]), Level::OneFactor, "/cloud/"),
            Decision::Allow
        );
    }

    #[test]
    fn levels_round_trip_through_their_numbers() {
        for level in [Level::OneFactor, Level::TwoFactor] {
            assert_eq!(Level::from_number(i64::from(level.number())), Some(level));
        }
        assert_eq!(Level::from_number(0), None);
    }
}
