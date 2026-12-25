//! The app password of a device that signs in by itself. A computer set up
//! with `losos` says its own name, so setting it up again replaces its old
//! entry in LosOS Cloud's Devices instead of adding another.

use super::auth::Auth;
use super::nc::device_name;
use super::store::{Store, StoreError};
use rusqlite::params;

impl Auth {
    /// An app password for the client that sent `agent` as its `User-Agent`.
    /// lososd names one of `login`'s computers there
    /// (`crate::devices::credential_name`); other apps only say what they are.
    /// # Errors
    /// When the store fails.
    pub(crate) fn device_password(
        &self,
        store: &Store,
        login: &str,
        agent: &str,
    ) -> Result<(i64, String), StoreError> {
        if !agent.starts_with(&crate::devices::credential_name("")) {
            return self.new_app_password(store, login, &device_name(agent));
        }
        let (id, password) = self.new_app_password(store, login, agent)?;
        store.with_db(|db| {
            db.execute(
                "DELETE FROM app_passwords WHERE login = ?1 AND name = ?2 AND id <> ?3",
                params![login, agent, id],
            )?;
            Ok(())
        })?;
        Ok((id, password))
    }
}

#[cfg(test)]
mod tests;
