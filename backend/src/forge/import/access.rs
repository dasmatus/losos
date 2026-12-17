//! Who may work where, and the tokens they work with.

use super::{int, mapped, remember, scopes, text, time, Run};
use rusqlite::params;
use std::collections::BTreeMap;

impl Run<'_, '_> {
    /// Collaborators, and an organisation's members on its repositories.
    pub(super) fn collaborators(&mut self, repo_owner: &BTreeMap<i64, i64>) -> anyhow::Result<()> {
        for row in &self.tables["collaboration"] {
            let (Some(repo), Some(user)) = (
                mapped(self.tx, "repo", int(row, "repo_id"))?,
                mapped(self.tx, "user", int(row, "user_id"))?,
            ) else {
                self.report.note(format!(
                    "A collaborator of a repository that was left out (Forgejo row {}).",
                    int(row, "id")
                ));
                continue;
            };
            let permission = match int(row, "mode") {
                1 => "read",
                2 => "write",
                _ => "admin",
            };
            self.tx.execute(
                "INSERT INTO collaborators (repo_id, user_id, permission) VALUES (?1, ?2, ?3)
                 ON CONFLICT (repo_id, user_id) DO NOTHING",
                params![repo, user, permission],
            )?;
            self.report.count("collaboration");
        }
        for row in &self.tables["org_user"] {
            let org = int(row, "org_id");
            let Some(member) = mapped(self.tx, "user", int(row, "uid"))? else {
                continue;
            };
            for (repo_f, _) in repo_owner.iter().filter(|(_, owner)| **owner == org) {
                if let Some(repo) = mapped(self.tx, "repo", *repo_f)? {
                    self.tx.execute(
                        "INSERT INTO collaborators (repo_id, user_id, permission)
                         VALUES (?1, ?2, 'write') ON CONFLICT (repo_id, user_id) DO NOTHING",
                        params![repo, member],
                    )?;
                }
            }
            self.report.count("org_user");
        }
        Ok(())
    }

    /// Tokens, hashed as Forgejo hashed them so they keep working.
    pub(super) fn tokens(&mut self) -> anyhow::Result<()> {
        for row in &self.tables["access_token"] {
            let id = int(row, "id");
            let name = text(row, "name");
            let Some(user) = mapped(self.tx, "user", int(row, "uid"))? else {
                self.report.note(format!(
                    "The token \"{name}\" belonged to an account that was left out."
                ));
                continue;
            };
            if mapped(self.tx, "token", id)?.is_some() {
                self.report.count("access_token");
                continue;
            }
            let (hash, salt, last_eight) = (
                text(row, "token_hash"),
                text(row, "token_salt"),
                text(row, "token_last_eight"),
            );
            if hash.is_empty() || salt.is_empty() || last_eight.len() != 8 {
                self.report.note(format!(
                    "The token \"{name}\" was stored in a form LosOS Repos cannot check; make a \
                     new one with `losos repos setup`."
                ));
                continue;
            }
            let granted = scopes(&text(row, "scope"));
            if granted.is_empty() {
                self.report.note(format!(
                    "The token \"{name}\" only allowed things LosOS Repos does not have ({}).",
                    text(row, "scope")
                ));
                continue;
            }
            // A token of the same name made since keeps the name; this one is
            // told apart.
            let taken: bool = self.tx.query_row(
                "SELECT EXISTS (SELECT 1 FROM tokens WHERE user_id = ?1 AND name = ?2)",
                params![user, name],
                |r| r.get(0),
            )?;
            let local_name = if taken {
                format!("{name} (from Forgejo)")
            } else {
                name.clone()
            };
            self.tx.execute(
                "INSERT INTO tokens (user_id, name, hash, last_eight, scopes, created, last_used, salt)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, NULL, ?7)",
                params![
                    user,
                    local_name,
                    hash,
                    last_eight,
                    granted.join(","),
                    time(row, "created_unix"),
                    salt,
                ],
            )?;
            remember(self.tx, "token", id, self.tx.last_insert_rowid())?;
            self.report.count("access_token");
        }
        Ok(())
    }
}
