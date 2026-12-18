//! Second factors as Authelia keeps them, for a box still on Authelia:
//! read which a person has, and remove them all for an administrator's
//! reset.

use super::sqlite_file::SqliteFile;
use super::{Factors, SignIn};

/// Authelia's database.
pub struct AutheliaDb {
    file: SqliteFile,
}

impl AutheliaDb {
    #[must_use]
    pub fn new(file: SqliteFile) -> AutheliaDb {
        AutheliaDb { file }
    }

    /// `name`'s factors; none when Authelia has not made its database.
    #[must_use]
    pub fn factors(&self, name: &str) -> Factors {
        let factors = self.read(name);
        self.file.give_back();
        factors
    }

    fn read(&self, name: &str) -> Factors {
        let Some(db) = self.file.open(false) else {
            return Factors::default();
        };
        let app = db
            .query_row(
                "SELECT COUNT(*) FROM totp_configurations WHERE username = ?1",
                [name],
                |r| r.get::<_, i64>(0),
            )
            .is_ok_and(|n| n > 0);
        let passkeys = db
            .prepare("SELECT description FROM webauthn_credentials WHERE username = ?1 ORDER BY created_at")
            .and_then(|mut q| q.query_map([name], |r| r.get::<_, String>(0))?.collect::<Result<Vec<_>, _>>())
            .unwrap_or_default();
        Factors {
            app,
            passkeys,
            service: SignIn::Authelia,
        }
    }

    /// Remove every factor of `name`.
    ///
    /// # Errors
    /// When the database cannot be written.
    pub fn reset(&self, name: &str) -> anyhow::Result<()> {
        let done = self.delete(name);
        self.file.give_back();
        done
    }

    fn delete(&self, name: &str) -> anyhow::Result<()> {
        let Some(db) = self.file.open(true) else {
            return Ok(());
        };
        // The codes already used go too: Authelia refuses a code from a new
        // app in a 30-second step an old one was used in, so someone who
        // signed in a moment ago could not add their new app.
        for table in [
            "totp_configurations",
            "totp_history",
            "webauthn_credentials",
        ] {
            match db.execute(&format!("DELETE FROM {table} WHERE username = ?1"), [name]) {
                Ok(_) => {}
                Err(rusqlite::Error::SqliteFailure(_, Some(msg)))
                    if msg.contains("no such table") => {}
                Err(e) => return Err(anyhow::anyhow!("removing {name}'s second factors: {e}")),
            }
        }
        Ok(())
    }
}
