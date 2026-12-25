//! Building a [`Login`] from explicit rqlite or the environment.

use std::path::{Path, PathBuf};

use super::own_store::OwnStore;
use super::{sqlite_file, Login};
use crate::signon::sql::RqliteAt;

/// Where the login files live when nothing else is given.
#[derive(Clone, Copy)]
enum Fallback {
    Dir,
    Store,
}

impl Fallback {
    fn path(self) -> &'static str {
        match self {
            Self::Dir => "/var/lib/losos-identity",
            Self::Store => "/var/lib/losos-login/sessions.sqlite3",
        }
    }
}

impl Login {
    /// The files in `dir` with factor storage in the rqlite at `access`.
    ///
    /// # Errors
    /// When the URL is not an `https://` one.
    pub fn with_rqlite(dir: impl Into<PathBuf>, access: &RqliteAt) -> anyhow::Result<Login> {
        Ok(Login {
            dir: dir.into(),
            store: OwnStore::rqlite(access)?,
            lock: std::sync::Mutex::new(()),
        })
    }

    /// `$LOSOS_PEOPLE_FILE`'s directory, factors in
    /// `$LOSOS_LOGIN_RQLITE_URL` when set, else `$LOSOS_LOGIN_STORE`.
    #[must_use]
    pub fn from_env(people: &Path) -> Login {
        let dir = people
            .parent()
            .map_or_else(|| PathBuf::from(Fallback::Dir.path()), Path::to_path_buf);
        let rqlite = RqliteAt::from_env()
            .and_then(|access| access.as_ref().map(OwnStore::rqlite).transpose());
        let store = rqlite.unwrap_or_else(|error| {
            tracing::error!(?error, "LosOS Login's rqlite cannot be opened");
            Some(OwnStore::Unusable(format!("{error:#}")))
        });
        let store = store.unwrap_or_else(|| {
            OwnStore::new(sqlite_file::SqliteFile::from_env(
                "LOSOS_LOGIN_STORE",
                Path::new(Fallback::Store.path()),
            ))
        });
        Login {
            dir,
            store,
            lock: std::sync::Mutex::new(()),
        }
    }
}
