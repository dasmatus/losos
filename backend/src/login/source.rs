//! Which sign-in service keeps the box's second factors: Authelia, or
//! LosOS Login's own `losos-login` (`LOSOS_IDENTITY=losos-login`).

use super::authelia_db::AutheliaDb;
use super::own_store::OwnStore;
use super::sqlite_file::SqliteFile;
use super::Factors;
use serde::Serialize;

/// The service, as the account pane is told.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SignIn {
    /// Factors are added on Authelia's page, behind its mailed code.
    #[default]
    Authelia,
    /// Factors are added on the account pane, behind the password.
    LososLogin,
}

impl SignIn {
    /// The service `LOSOS_IDENTITY` names (`modules/identity.nix`), if
    /// the box signs people in itself at all.
    #[must_use]
    pub fn from_env() -> Option<SignIn> {
        match std::env::var("LOSOS_IDENTITY").ok()?.as_str() {
            "authelia" => Some(Self::Authelia),
            "losos-login" => Some(Self::LososLogin),
            _ => None,
        }
    }
}

/// Where the factors are read from and removed.
pub enum Source {
    Authelia(AutheliaDb),
    LososLogin(OwnStore),
}

impl Source {
    /// `LOSOS_IDENTITY`, with `LOSOS_LOGIN_STORE` for `losos-login`'s file
    /// and `authelia_db` for Authelia's.
    #[must_use]
    pub fn from_env(authelia_db: SqliteFile) -> Source {
        if SignIn::from_env() != Some(SignIn::LososLogin) {
            return Self::Authelia(AutheliaDb::new(authelia_db));
        }
        let store = std::env::var_os("LOSOS_LOGIN_STORE")
            .filter(|v| !v.is_empty())
            .map_or_else(
                || "/var/lib/losos-login/sessions.sqlite3".into(),
                std::path::PathBuf::from,
            );
        Self::LososLogin(OwnStore::new(SqliteFile::new(store)))
    }

    /// `name`'s factors.
    #[must_use]
    pub fn factors(&self, name: &str) -> Factors {
        match self {
            Self::Authelia(db) => db.factors(name),
            Self::LososLogin(store) => store.factors(name),
        }
    }

    /// Remove every factor of `name`.
    ///
    /// # Errors
    /// When the store cannot be written.
    pub fn reset(&self, name: &str) -> anyhow::Result<()> {
        match self {
            Self::Authelia(db) => db.reset(name),
            Self::LososLogin(store) => store.reset(name),
        }
    }
}
