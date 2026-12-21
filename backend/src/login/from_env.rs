//! Building a [`Login`] from explicit rqlite or the environment.

use std::path::{Path, PathBuf};

use super::own_store::OwnStore;
use super::{sqlite_file, Login};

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
    /// The files in `dir` with factor storage at `url` in rqlite.
    ///
    /// # Errors
    /// When `url` is not a usable `http://` rqlite URL.
    pub fn with_rqlite(dir: impl Into<PathBuf>, url: &str) -> anyhow::Result<Login> {
        Ok(Login {
            dir: dir.into(),
            store: OwnStore::rqlite(url)?,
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
        let rqlite = std::env::var("LOSOS_LOGIN_RQLITE_URL")
            .ok()
            .filter(|url| !url.is_empty());
        let store = rqlite.and_then(|url| match OwnStore::rqlite(&url) {
            Ok(store) => Some(store),
            Err(error) => {
                tracing::error!(?error, "bad LOSOS_LOGIN_RQLITE_URL");
                None
            }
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
