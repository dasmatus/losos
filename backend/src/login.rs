//! LosOS Login's own rules for the people on a box that signs them in
//! itself (`modules/identity.nix`): two-factor sign-in and passwords that
//! run out.
//!
//! `losos-login` keeps each person's second factors in its own file; this
//! daemon only reads which ones a person has, and removes them when an
//! administrator resets them for someone who lost a phone. Two marks in the
//! people file carry the outcome to LosOS Login:
//!
//!   * [`crate::people::TWO_FACTOR`]: the person has a second factor, so
//!     LosOS Login asks for it on every sign-in.
//!   * [`crate::people::LOCKED`]: a rule caught them (two-factor sign-in is
//!     required and they have none, or their password is older than the
//!     box allows). LosOS Login keeps them out of LosOS Cloud and LosOS
//!     Repos, and this daemon lets them into their own account and nothing
//!     else until they comply.
//!
//! The rules and the date each password was last set live beside the people
//! file, root's only (`rules.json`, `passwords.json`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde::{Deserialize, Serialize};

const DEFAULT_DIR: &str = "/var/lib/losos-identity";
const DEFAULT_STORE: &str = "/var/lib/losos-login/sessions.sqlite3";
/// The longest a password may be kept, when the rule is on: a little over
/// three years, so a typo cannot turn into a number that never trips.
pub const MAX_PASSWORD_DAYS: u32 = 1200;
const DAY_SECS: u64 = 24 * 60 * 60;

/// What an administrator sets on the Users pane.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Rules {
    /// Everyone needs an authenticator app or a passkey.
    #[serde(default)]
    pub two_factor: bool,
    /// A password runs out this many days after it was set; 0 never.
    #[serde(default)]
    pub password_days: u32,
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

#[cfg(test)]
mod factor_tests;
mod own_store;
pub mod service;
pub mod sqlite_file;

use own_store::OwnStore;
pub use service::SignIn;

/// A person's second factors, as `losos-login` stores them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Factors {
    /// An authenticator app (TOTP).
    pub app: bool,
    /// The names of their passkeys and security keys.
    pub passkeys: Vec<String>,
}

impl Factors {
    pub(crate) fn any(&self) -> bool {
        self.app || !self.passkeys.is_empty()
    }
}

/// What holds `rules` against a person with `factors` whose password was
/// set at `set_at` (seconds since the epoch), at `now`.
pub(crate) fn reasons(rules: Rules, factors: &Factors, set_at: u64, now: u64) -> Vec<Reason> {
    let mut out = Vec::new();
    if rules.two_factor && !factors.any() {
        out.push(Reason::TwoFactor);
    }
    if let Some(until) = expires_at(rules, set_at) {
        if now >= until {
            out.push(Reason::Password);
        }
    }
    out
}

/// When a password set at `set_at` runs out under `rules`, if it does.
pub(crate) fn expires_at(rules: Rules, set_at: u64) -> Option<u64> {
    (rules.password_days > 0).then(|| set_at + u64::from(rules.password_days) * DAY_SECS)
}

/// The files beside the people file and `losos-login`'s own.
pub struct Login {
    dir: PathBuf,
    store: OwnStore,
    lock: Mutex<()>,
}

fn env_path(name: &str, default: &str) -> PathBuf {
    std::env::var_os(name)
        .filter(|v| !v.is_empty())
        .map_or_else(|| PathBuf::from(default), PathBuf::from)
}

pub(crate) fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

impl Login {
    /// The files in `dir`, with factors in `losos-login`'s `store`.
    pub fn new(dir: impl Into<PathBuf>, store: impl Into<PathBuf>) -> Login {
        Login {
            dir: dir.into(),
            store: OwnStore::new(sqlite_file::SqliteFile::new(store)),
            lock: Mutex::new(()),
        }
    }

    /// `$LOSOS_PEOPLE_FILE`'s directory, and `$LOSOS_LOGIN_STORE` for
    /// `losos-login`'s file.
    pub fn from_env(people: &Path) -> Login {
        let dir = people
            .parent()
            .map_or_else(|| PathBuf::from(DEFAULT_DIR), Path::to_path_buf);
        Login::new(dir, env_path("LOSOS_LOGIN_STORE", DEFAULT_STORE))
    }

    fn read_json<T: for<'de> Deserialize<'de> + Default>(&self, file: &str) -> T {
        std::fs::read(self.dir.join(file))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    fn write_json<T: Serialize>(&self, file: &str, value: &T) -> anyhow::Result<()> {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        std::fs::create_dir_all(&self.dir)?;
        let tmp = self.dir.join(format!(".{file}.tmp"));
        {
            let mut f = std::fs::OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .mode(0o600)
                .open(&tmp)?;
            f.write_all(&serde_json::to_vec_pretty(value)?)?;
            f.write_all(b"\n")?;
            f.sync_all()?;
        }
        std::fs::rename(&tmp, self.dir.join(file))?;
        Ok(())
    }

    pub fn rules(&self) -> Rules {
        let _g = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        self.read_json("rules.json")
    }

    pub(crate) fn set_rules(&self, rules: Rules) -> anyhow::Result<()> {
        if rules.password_days > MAX_PASSWORD_DAYS {
            anyhow::bail!("a password can be kept for at most {MAX_PASSWORD_DAYS} days");
        }
        let _g = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        self.write_json("rules.json", &rules)
    }

    /// When `name` last set a password. A person with no date yet (an
    /// account older than the rule) gets `now`, so turning the rule on
    /// gives everyone its full span rather than locking them at once.
    pub fn password_set(&self, name: &str, now: u64) -> u64 {
        let _g = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        let mut dates: BTreeMap<String, u64> = self.read_json("passwords.json");
        if let Some(at) = dates.get(name) {
            return *at;
        }
        dates.insert(name.to_string(), now);
        if let Err(e) = self.write_json("passwords.json", &dates) {
            tracing::warn!(error = ?e, "could not record when a password was set");
        }
        now
    }

    /// `name` set a password at `at`.
    pub(crate) fn record_password(&self, name: &str, at: u64) -> anyhow::Result<()> {
        let _g = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        let mut dates: BTreeMap<String, u64> = self.read_json("passwords.json");
        dates.insert(name.to_string(), at);
        self.write_json("passwords.json", &dates)
    }

    /// Forget `name`'s date, when they are removed.
    pub(crate) fn forget(&self, name: &str) -> anyhow::Result<()> {
        let _g = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        let mut dates: BTreeMap<String, u64> = self.read_json("passwords.json");
        if dates.remove(name).is_some() {
            self.write_json("passwords.json", &dates)?;
        }
        Ok(())
    }

    /// `name`'s second factors; none before `losos-login` made its file.
    pub fn factors(&self, name: &str) -> Factors {
        self.store.factors(name)
    }

    /// Remove every second factor `name` has, for someone who lost the
    /// phone or key they signed in with.
    pub(crate) fn reset_factors(&self, name: &str) -> anyhow::Result<()> {
        self.store.reset(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rules_hold_people_to_their_account() {
        let none = Factors::default();
        let app = Factors {
            app: true,
            ..Factors::default()
        };
        let key = Factors {
            passkeys: vec!["laptop".into()],
            ..Factors::default()
        };
        let off = Rules::default();
        assert!(reasons(off, &none, 0, 10 * DAY_SECS).is_empty());
        let two = Rules {
            two_factor: true,
            password_days: 0,
        };
        assert_eq!(reasons(two, &none, 0, 0), vec![Reason::TwoFactor]);
        assert!(reasons(two, &app, 0, 0).is_empty());
        assert!(reasons(two, &key, 0, 0).is_empty());
        let days = Rules {
            two_factor: false,
            password_days: 30,
        };
        assert!(reasons(days, &none, 0, 30 * DAY_SECS - 1).is_empty());
        assert_eq!(
            reasons(days, &none, 0, 30 * DAY_SECS),
            vec![Reason::Password]
        );
        let both = Rules {
            two_factor: true,
            password_days: 30,
        };
        assert_eq!(
            reasons(both, &none, 0, 31 * DAY_SECS),
            vec![Reason::TwoFactor, Reason::Password]
        );
    }

    #[test]
    fn rules_and_dates_round_trip_and_an_unknown_date_starts_now() {
        let dir = assert_fs::TempDir::new().unwrap();
        let login = Login::new(dir.path(), dir.path().join("sessions.sqlite3"));
        assert_eq!(login.rules(), Rules::default());
        let rules = Rules {
            two_factor: true,
            password_days: 90,
        };
        login.set_rules(rules).unwrap();
        assert_eq!(login.rules(), rules);
        assert!(login
            .set_rules(Rules {
                two_factor: false,
                password_days: MAX_PASSWORD_DAYS + 1
            })
            .is_err());
        assert_eq!(login.password_set("eva", 500), 500);
        assert_eq!(
            login.password_set("eva", 900),
            500,
            "the first sight is kept"
        );
        login.record_password("eva", 1000).unwrap();
        assert_eq!(login.password_set("eva", 2000), 1000);
        login.forget("eva").unwrap();
        assert_eq!(login.password_set("eva", 3000), 3000);
    }
}
