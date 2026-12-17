//! Labels, issues and pull requests.

use super::{flag, int, mapped, remember, text, time, Row, Run};
use rusqlite::params;

impl Run<'_, '_> {
    pub(super) fn labels(&mut self) -> anyhow::Result<()> {
        for row in &self.tables["label"] {
            let id = int(row, "id");
            let name = text(row, "name");
            let Some(repo) = mapped(self.tx, "repo", int(row, "repo_id"))? else {
                if int(row, "org_id") > 0 {
                    self.report.note(format!(
                        "The organisation-wide label \"{name}\" was left out; issues that had it \
                         say so in the database dump."
                    ));
                } else {
                    self.report.note(format!(
                        "The label \"{name}\" of a repository that was left out."
                    ));
                }
                continue;
            };
            if mapped(self.tx, "label", id)?.is_none() {
                self.tx.execute(
                    "INSERT INTO labels (repo_id, name, color, description) VALUES (?1, ?2, ?3, ?4)
                     ON CONFLICT (repo_id, name) DO NOTHING",
                    params![repo, name, text(row, "color"), text(row, "description")],
                )?;
                let local: i64 = self.tx.query_row(
                    "SELECT id FROM labels WHERE repo_id = ?1 AND name = ?2",
                    params![repo, name],
                    |r| r.get(0),
                )?;
                remember(self.tx, "label", id, local)?;
            }
            self.report.count("label");
        }
        Ok(())
    }

    /// Who wrote a row: the imported account, if any, and the name shown.
    pub(super) fn poster(&self, row: &Row, key: &str) -> rusqlite::Result<(Option<i64>, String)> {
        let user = mapped(self.tx, "user", int(row, key))?;
        let mut name = text(row, "original_author");
        if name.is_empty() {
            name = "ghost".to_string();
        }
        Ok((user, name))
    }

    pub(super) fn issues(&mut self) -> anyhow::Result<()> {
        for row in &self.tables["issue"] {
            let id = int(row, "id");
            let number = int(row, "index");
            let Some(repo) = mapped(self.tx, "repo", int(row, "repo_id"))? else {
                self.report.note(format!(
                    "Issue #{number} of a repository that was left out (Forgejo issue {id})."
                ));
                continue;
            };
            if mapped(self.tx, "issue", id)?.is_none() {
                let (poster_id, poster_name) = self.poster(row, "poster_id")?;
                let closed = flag(row, "is_closed");
                self.tx.execute(
                    "INSERT INTO issues (repo_id, number, poster_id, poster_name, title, body,
                                         closed, is_pull, created, updated, closed_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                    params![
                        repo,
                        number,
                        poster_id,
                        poster_name,
                        text(row, "name"),
                        text(row, "content"),
                        closed,
                        flag(row, "is_pull"),
                        time(row, "created_unix"),
                        time(row, "updated_unix"),
                        closed.then(|| time(row, "closed_unix")),
                    ],
                )?;
                remember(self.tx, "issue", id, self.tx.last_insert_rowid())?;
            }
            self.report.count("issue");
        }
        Ok(())
    }

    /// A pull request is an issue with branches.
    pub(super) fn pulls(&mut self) -> anyhow::Result<()> {
        for row in &self.tables["pull_request"] {
            let Some(issue) = mapped(self.tx, "issue", int(row, "issue_id"))? else {
                self.report.note(format!(
                    "A pull request whose issue was left out (Forgejo row {}).",
                    int(row, "id")
                ));
                continue;
            };
            let (head_repo, base_repo) = (int(row, "head_repo_id"), int(row, "base_repo_id"));
            let mut head = text(row, "head_branch");
            if head_repo != 0 && head_repo != base_repo {
                if let Some(fork) = mapped(self.tx, "repo", head_repo)? {
                    let (o, n): (String, String) = self.tx.query_row(
                        "SELECT u.login, r.name FROM repos r JOIN users u ON u.id = r.owner_id
                         WHERE r.id = ?1",
                        [fork],
                        |r| Ok((r.get(0)?, r.get(1)?)),
                    )?;
                    head = format!("{o}/{n}:{head}");
                }
            }
            let merge_commit = text(row, "merged_commit_id");
            self.tx.execute(
                "UPDATE issues SET is_pull = 1, head_branch = ?2, base_branch = ?3, merged = ?4,
                                   merge_commit = ?5 WHERE id = ?1",
                params![
                    issue,
                    head,
                    text(row, "base_branch"),
                    flag(row, "has_merged"),
                    (!merge_commit.is_empty()).then_some(merge_commit),
                ],
            )?;
            self.report.count("pull_request");
        }
        Ok(())
    }
}
