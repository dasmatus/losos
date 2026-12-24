//! The app password of a device that signs in by itself. A computer set up
//! with `losos` says its own name, so setting it up again replaces its old
//! entry in LosOS Cloud's Devices instead of adding another.

use super::auth::Auth;
use super::nc::device_name;
use super::store::{Store, StoreError};
use losos_db::params;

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
mod tests {
    use super::*;

    #[test]
    fn a_computer_set_up_again_keeps_one_entry() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path()).unwrap();
        let auth = Auth::new(&store).unwrap();
        let mint = |login: &str, agent: &str| auth.device_password(&store, login, agent).unwrap();
        mint("eva", "LosOS on windows-desktop");
        mint("eva", "LosOS on laptop");
        mint("ada", "LosOS on laptop");
        let (last, _) = mint("eva", "LosOS on laptop");
        let kept = Auth::app_passwords(&store, "eva").unwrap();
        let mut names: Vec<&str> = kept.iter().map(|d| d.name.as_str()).collect();
        names.sort_unstable();
        assert_eq!(names, ["LosOS on laptop", "LosOS on windows-desktop"]);
        assert!(kept.iter().any(|d| d.id == last));
        assert_eq!(Auth::app_passwords(&store, "ada").unwrap().len(), 1);
    }

    #[test]
    fn two_phones_that_say_the_same_both_stay() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path()).unwrap();
        let auth = Auth::new(&store).unwrap();
        for _ in 0..2 {
            let agent = "Mozilla/5.0 (Android) sync";
            auth.device_password(&store, "eva", agent).unwrap();
        }
        assert_eq!(Auth::app_passwords(&store, "eva").unwrap().len(), 2);
    }
}
