//! Building a [`Login`] from explicit rqlite or the environment.

use std::path::{Path, PathBuf};

use super::own_store::OwnStore;
use super::{Login, SignIn};
use crate::signon::sql::RqliteAt;

/// Where the login files live when nothing else is given.
#[derive(Clone, Copy)]
enum Fallback {
    Dir,
}

impl Fallback {
    fn path(self) -> &'static str {
        match self {
            Self::Dir => "/var/lib/losos-identity",
        }
    }
}

impl Login {
    fn with(dir: impl Into<PathBuf>, store: OwnStore) -> Login {
        Login {
            dir: dir.into(),
            store,
            lock: std::sync::Mutex::new(()),
        }
    }

    /// The files in `dir`, on a box where nobody signs in.
    pub fn nobody(dir: impl Into<PathBuf>) -> Login {
        Login::with(dir, OwnStore::Nobody)
    }

    /// The files in `dir` with factor storage in the rqlite at `access`.
    ///
    /// # Errors
    /// When the URL is not an `https://` one.
    pub fn with_rqlite(dir: impl Into<PathBuf>, access: &RqliteAt) -> anyhow::Result<Login> {
        Ok(Login::with(dir, OwnStore::rqlite(access)?))
    }

    /// `$LOSOS_PEOPLE_FILE`'s directory, factors in the rqlite
    /// `$LOSOS_LOGIN_RQLITE_URL` names.
    #[must_use]
    pub fn from_env(people: &Path) -> Login {
        let dir = people
            .parent()
            .map_or_else(|| PathBuf::from(Fallback::Dir.path()), Path::to_path_buf);
        let rqlite = RqliteAt::from_env()
            .and_then(|access| access.as_ref().map(OwnStore::rqlite).transpose());
        let store = match rqlite {
            Ok(Some(store)) => store,
            Ok(None) if SignIn::from_env().is_none() => OwnStore::Nobody,
            Ok(None) => OwnStore::Unusable("LOSOS_LOGIN_RQLITE_URL is not set".into()),
            Err(error) => {
                tracing::error!(?error, "LosOS Login's rqlite cannot be opened");
                OwnStore::Unusable(format!("{error:#}"))
            }
        };
        Login::with(dir, store)
    }
}
