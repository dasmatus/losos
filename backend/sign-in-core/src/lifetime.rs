//! How long a session lasts. The same lengths LosOS Login had under
//! Authelia (`modules/identity.nix`), so nobody notices the switch.

/// One of the limits a session is held to, in seconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lifetime {
    /// A session nobody used for this long ends: two hours.
    Inactivity,
    /// A session ends this long after the sign-in, used or not: twelve hours.
    Expiration,
    /// "Keep me signed in" stretches both limits to a month.
    Remember,
    /// A browser nobody signed in with for this long is no longer known.
    KnownBrowser,
}

impl Lifetime {
    /// The limit in seconds.
    #[must_use]
    pub fn seconds(self) -> u64 {
        match self {
            Self::Inactivity => 2 * 60 * 60,
            Self::Expiration => 12 * 60 * 60,
            Self::Remember => 30 * 24 * 60 * 60,
            Self::KnownBrowser => 180 * 24 * 60 * 60,
        }
    }

    /// The idle limit of a session, with or without "keep me signed in".
    #[must_use]
    pub fn idle(remember: bool) -> u64 {
        if remember {
            Self::Remember.seconds()
        } else {
            Self::Inactivity.seconds()
        }
    }

    /// The absolute limit of a session, with or without "keep me signed in".
    #[must_use]
    pub fn absolute(remember: bool) -> u64 {
        if remember {
            Self::Remember.seconds()
        } else {
            Self::Expiration.seconds()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Lifetime;

    #[test]
    fn remembering_stretches_both_limits() {
        assert_eq!(Lifetime::idle(false), 7_200);
        assert_eq!(Lifetime::absolute(false), 43_200);
        assert_eq!(Lifetime::idle(true), Lifetime::absolute(true));
        assert!(Lifetime::idle(true) > Lifetime::absolute(false));
    }
}
