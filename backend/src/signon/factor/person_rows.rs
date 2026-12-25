//! A person's factors as a whole: what they have, for the rules and the
//! account pane, and removing all of them for someone who lost a phone.

use super::rows::PasskeyRow;
use super::rows::{Rows, Summary};
use crate::signon::sql::SqlValue;

impl Rows<'_> {
    /// What `name` has: whether an app, and their passkeys' labels.
    ///
    /// # Errors
    /// When the database fails.
    pub fn summary(&self, name: &str) -> anyhow::Result<Summary> {
        let app = self.app(name)?.is_some();
        let passkeys = self
            .passkeys(name)?
            .into_iter()
            .map(PasskeyRow::into_label)
            .collect();
        Ok(Summary::new(app, passkeys))
    }

    /// Whether `name` has any second factor.
    ///
    /// # Errors
    /// When the database fails.
    pub fn any(&self, name: &str) -> anyhow::Result<bool> {
        let summary = self.summary(name)?;
        Ok(summary.app() || !summary.passkeys().is_empty())
    }

    /// Remove every factor of `name` and their passkey handle.
    ///
    /// # Errors
    /// When the database fails.
    pub fn remove_all(&self, name: &str) -> anyhow::Result<()> {
        let value = SqlValue::text(name);
        self.db().transaction(&[
            ("DELETE FROM totp WHERE name = ?1", vec![value.clone()]),
            ("DELETE FROM passkeys WHERE name = ?1", vec![value.clone()]),
            ("DELETE FROM passkey_people WHERE name = ?1", vec![value]),
        ])?;
        Ok(())
    }
}
