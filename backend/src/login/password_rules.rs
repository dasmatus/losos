//! The box's own password rules (`crate::password_rules`), kept beside the
//! sign-in rules in `password-rules.json`.

use std::sync::PoisonError;

use super::Login;
use crate::password_rules::PasswordRules;

impl Login {
    pub(crate) fn password_rules(&self) -> PasswordRules {
        let _held = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        self.read_json("password-rules.json")
    }

    /// Save rules [`PasswordRules::validate`] let through.
    pub(crate) fn set_password_rules(&self, rules: &PasswordRules) -> anyhow::Result<()> {
        let _held = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        self.write_json("password-rules.json", rules)
    }
}
