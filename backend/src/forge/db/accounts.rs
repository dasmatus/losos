//! The account of a signed-in person, made at their first request.

use super::{Store, User};
use losos_db::params;

impl User {
    /// Whether the record already says what a sign-in says. An empty name
    /// or address says nothing.
    fn already_says(&self, full_name: &str, email: &str) -> bool {
        (full_name.is_empty() || self.full_name == full_name)
            && (email.is_empty() || self.email == email)
    }
}

impl Store {
    /// The account `login`, made if it is not there. A name or address
    /// given replaces the one on record; an empty one leaves it. Every
    /// signed-in request asks this, so it writes only what is new: a read
    /// goes on while the backup holds the file.
    pub(crate) fn ensure_user(
        &self,
        login: &str,
        full_name: &str,
        email: &str,
    ) -> anyhow::Result<User> {
        crate::forge::names::owner(login).map_err(|e| anyhow::anyhow!(e))?;
        if let Some(user) = self.user(login)? {
            if user.already_says(full_name, email) {
                return Ok(user);
            }
        }
        self.write_user(login, full_name, email)?;
        self.user(login)?
            .ok_or_else(|| anyhow::anyhow!("the account {login} vanished"))
    }

    fn write_user(&self, login: &str, full_name: &str, email: &str) -> anyhow::Result<()> {
        let conn = self.conn();
        conn.execute(
            "INSERT INTO users (login, lower_login, full_name, email, created)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT (lower_login) DO NOTHING",
            params![
                login,
                login.to_lowercase(),
                full_name,
                email,
                crate::forge::now()
            ],
        )?;
        if !full_name.is_empty() {
            conn.execute(
                "UPDATE users SET full_name = ?2 WHERE lower_login = ?1",
                params![login.to_lowercase(), full_name],
            )?;
        }
        if !email.is_empty() {
            conn.execute(
                "UPDATE users SET email = ?2 WHERE lower_login = ?1",
                params![login.to_lowercase(), email],
            )?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
