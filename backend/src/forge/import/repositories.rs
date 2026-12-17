//! Forgejo's repositories, kept where their Git data already is.

use super::super::db::Visibility;
use super::super::{names, repo_path};
use super::{flag, int, mapped, remember, text, time, Run};
use anyhow::Context;
use rusqlite::params;
use std::collections::BTreeMap;
use std::path::Path;

impl Run<'_, '_> {
    /// Every repository with Git data on disk. Hands back each Forgejo
    /// repository's Forgejo owner, for the organisations' members.
    pub(super) fn repositories(&mut self, repos_root: &Path) -> anyhow::Result<BTreeMap<i64, i64>> {
        // Forgejo repository -> Forgejo owner.
        let mut repo_owner: BTreeMap<i64, i64> = BTreeMap::new();
        // Forgejo's owner visibility: 0 public, 1 limited (signed-in only),
        // 2 private. A repository that is not private reads no wider than its
        // owner does.
        let owner_visibility: BTreeMap<i64, i64> = self.tables["user"]
            .iter()
            .map(|u| (int(u, "id"), int(u, "visibility")))
            .collect();
        for row in &self.tables["repository"] {
            let id = int(row, "id");
            let owner_f = int(row, "owner_id");
            let name = text(row, "name");
            let Some(owner) = mapped(self.tx, "user", owner_f)? else {
                self.report.note(format!(
                    "The repository \"{}/{name}\" was left out: its owner was.",
                    text(row, "owner_name")
                ));
                continue;
            };
            let owner_login: String =
                self.tx
                    .query_row("SELECT login FROM users WHERE id = ?1", [owner], |r| {
                        r.get(0)
                    })?;
            if let Err(why) = names::repo(&name) {
                self.report.note(format!(
                    "The repository \"{owner_login}/{name}\" was left out: {why}. Its Git data \
                     is still on disk."
                ));
                continue;
            }
            if !repo_path(repos_root, &owner_login, &name).is_dir() {
                self.report.note(format!(
                    "The repository \"{owner_login}/{name}\" had no Git data on disk, so only \
                     its record was left out."
                ));
                continue;
            }
            // Forgejo's hooks call a `forgejo` binary that is gone, and would
            // refuse every push.
            let dir = repo_path(repos_root, &owner_login, &name);
            super::super::server::clear_hooks(&dir)
                .with_context(|| format!("clearing Forgejo's hooks in {}", dir.display()))?;
            repo_owner.insert(id, owner_f);
            let branch = match text(row, "default_branch") {
                b if b.is_empty() => "main".to_string(),
                b => b,
            };
            let visibility = if flag(row, "is_private") {
                Visibility::Private
            } else {
                match owner_visibility.get(&owner_f).copied().unwrap_or(0) {
                    0 => Visibility::Public,
                    1 => Visibility::Internal,
                    _ => Visibility::Private,
                }
            };
            if mapped(self.tx, "repo", id)?.is_none() {
                self.tx.execute(
                    "INSERT INTO repos (owner_id, name, lower_name, description, private,
                                        visibility, default_branch, created, updated)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
                     ON CONFLICT (owner_id, lower_name) DO UPDATE SET
                       description = excluded.description, private = excluded.private,
                       visibility = excluded.visibility,
                       default_branch = excluded.default_branch, created = excluded.created",
                    params![
                        owner,
                        name,
                        name.to_lowercase(),
                        text(row, "description"),
                        visibility != Visibility::Public,
                        visibility.as_str(),
                        branch,
                        time(row, "created_unix"),
                        time(row, "updated_unix"),
                    ],
                )?;
                let local: i64 = self.tx.query_row(
                    "SELECT id FROM repos WHERE owner_id = ?1 AND lower_name = ?2",
                    params![owner, name.to_lowercase()],
                    |r| r.get(0),
                )?;
                remember(self.tx, "repo", id, local)?;
            }
            self.report.count("repository");
        }
        Ok(repo_owner)
    }

    /// Point each fork at its imported parent.
    pub(super) fn forks(&mut self) -> anyhow::Result<()> {
        for row in &self.tables["repository"] {
            let fork = int(row, "fork_id");
            if fork > 0 {
                if let (Some(local), Some(parent)) = (
                    mapped(self.tx, "repo", int(row, "id"))?,
                    mapped(self.tx, "repo", fork)?,
                ) {
                    self.tx.execute(
                        "UPDATE repos SET fork_of = ?2 WHERE id = ?1",
                        params![local, parent],
                    )?;
                }
            }
        }
        Ok(())
    }
}
