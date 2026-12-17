//! Forgejo's accounts and organisations, as LosOS Repos accounts.

use super::super::names;
use super::{flag, int, mapped, remember, text, time, Run};
use rusqlite::params;
use std::collections::BTreeMap;

impl Run<'_, '_> {
    /// Every person and organisation; an organisation becomes an account.
    pub(super) fn accounts(&mut self) -> anyhow::Result<()> {
        let mut org_names: BTreeMap<i64, String> = BTreeMap::new();
        for row in &self.tables["user"] {
            let id = int(row, "id");
            let login = text(row, "name");
            let kind = int(row, "type");
            // 0 a person, 1 an organisation; anything else (bots, the ghost
            // account) has nothing of its own to carry.
            if kind != 0 && kind != 1 {
                self.report.note(format!(
                    "Forgejo's built-in account \"{login}\" (type {kind}) was left out."
                ));
                continue;
            }
            if let Err(why) = names::owner(&login) {
                self.report.note(format!(
                    "The account \"{login}\" was left out: {why}. Its rows are in the database dump."
                ));
                continue;
            }
            if mapped(self.tx, "user", id)?.is_none() {
                self.tx.execute(
                    "INSERT INTO users (login, lower_login, full_name, email, is_admin, created)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                     ON CONFLICT (lower_login) DO UPDATE SET
                       full_name = CASE WHEN users.full_name = '' THEN excluded.full_name
                                        ELSE users.full_name END,
                       email = CASE WHEN users.email = '' THEN excluded.email
                                    ELSE users.email END,
                       is_admin = users.is_admin OR excluded.is_admin",
                    params![
                        login,
                        login.to_lowercase(),
                        text(row, "full_name"),
                        if kind == 0 {
                            text(row, "email")
                        } else {
                            String::new()
                        },
                        kind == 0 && flag(row, "is_admin"),
                        time(row, "created_unix"),
                    ],
                )?;
                let local: i64 = self.tx.query_row(
                    "SELECT id FROM users WHERE lower_login = ?1",
                    [login.to_lowercase()],
                    |r| r.get(0),
                )?;
                remember(self.tx, "user", id, local)?;
            }
            if kind == 1 {
                org_names.insert(id, login.clone());
            }
            self.report.count("user");
        }
        for name in org_names.values() {
            self.report.note(format!(
                "The organisation \"{name}\" is an account of its own now; its members can \
                 work on its repositories as collaborators, its teams were not carried over."
            ));
        }
        Ok(())
    }
}
