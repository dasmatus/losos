//! What the box's sign-in rules say about a person: two-factor sign-in and
//! passwords that run out. lososd (`backend/src/login.rs`) keeps the rules,
//! the password dates and the factors, and writes the marks.

use alloc::string::String;
use alloc::vec::Vec;

use losos_people_core::group::Group;
use serde::{Deserialize, Serialize};

/// The numbers behind the rule on a password's age.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PasswordLimit {
    /// The most days a password may be kept, when the rule is on: a little
    /// over three years, so a typo cannot make a rule that never trips.
    LongestDays,
    /// Seconds in a day.
    DaySeconds,
}

impl PasswordLimit {
    /// The number.
    #[must_use]
    pub const fn value(self) -> u32 {
        match self {
            Self::LongestDays => 1200,
            Self::DaySeconds => 24 * 60 * 60,
        }
    }
}

/// What an administrator sets on the Users pane.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields,
)]
#[fields(get, new)]
#[serde(rename_all = "camelCase")]
pub struct Rules {
    /// Everyone needs an authenticator app or a passkey.
    #[serde(default)]
    two_factor: bool,
    /// A password runs out this many days after it was set; 0 never.
    #[serde(default)]
    password_days: u32,
}

/// Why a person is held to their own account.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Reason {
    /// Two-factor sign-in is required and they have no second factor.
    TwoFactor,
    /// Their password is older than the rule allows.
    Password,
}

/// A person's second factors, as `losos-login` stores them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(with, new)]
#[serde(rename_all = "camelCase")]
pub struct Factors {
    /// An authenticator app (TOTP).
    app: bool,
    /// The names of their passkeys and security keys.
    passkeys: Vec<String>,
}

impl Factors {
    /// Whether there is one at all.
    #[must_use]
    pub fn any(&self) -> bool {
        self.app || !self.passkeys.is_empty()
    }
}

impl Rules {
    /// Whether these rules may be saved.
    ///
    /// # Errors
    /// When a password could be kept longer than
    /// [`PasswordLimit::LongestDays`].
    pub fn check(self) -> anyhow::Result<()> {
        let longest = PasswordLimit::LongestDays.value();
        if self.password_days > longest {
            anyhow::bail!("a password can be kept for at most {longest} days");
        }
        Ok(())
    }

    /// When a password set at `set_at` (seconds since the epoch) runs out,
    /// if it does.
    #[must_use]
    pub fn expires_at(self, set_at: u64) -> Option<u64> {
        (self.password_days > 0).then(|| {
            set_at + u64::from(self.password_days) * u64::from(PasswordLimit::DaySeconds.value())
        })
    }

    /// What holds these rules against a person with `factors` whose
    /// password was set at `set_at`, at `now`.
    #[must_use]
    pub fn reasons(self, factors: &Factors, set_at: u64, now: u64) -> Vec<Reason> {
        let mut out = Vec::new();
        if self.two_factor && !factors.any() {
            out.push(Reason::TwoFactor);
        }
        if self.expires_at(set_at).is_some_and(|until| now >= until) {
            out.push(Reason::Password);
        }
        out
    }

    /// The marks that person carries in the people file: that they have a
    /// second factor, and that a rule holds them.
    #[must_use]
    pub fn marks(self, factors: &Factors, set_at: u64, now: u64) -> Vec<&'static str> {
        let mut want = Vec::new();
        if factors.any() {
            want.push(Group::TwoFactor.name());
        }
        if !self.reasons(factors, set_at, now).is_empty() {
            want.push(Group::Locked.name());
        }
        want
    }
}
