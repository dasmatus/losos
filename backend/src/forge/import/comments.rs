//! What people wrote on issues, and their labels and assignees.

use super::{int, mapped, remember, text, time, Run};
use rusqlite::params;
use std::collections::BTreeMap;

impl Run<'_, '_> {
    /// Comments: what people wrote. Timeline entries (a close, a label
    /// added, a commit referenced) are Forgejo's own bookkeeping and stay
    /// in the dump.
    pub(super) fn comments(&mut self) -> anyhow::Result<()> {
        let mut events: BTreeMap<i64, usize> = BTreeMap::new();
        for row in &self.tables["comment"] {
            let id = int(row, "id");
            let kind = int(row, "type");
            let body = text(row, "content");
            // 0 a comment, 21 a comment on a line of code, 22 a review.
            let body = match kind {
                0 => body,
                21 => format!(
                    "On `{}` line {}:\n\n{body}",
                    text(row, "tree_path"),
                    int(row, "line").abs()
                ),
                22 if !body.trim().is_empty() => body,
                _ => {
                    *events.entry(kind).or_default() += 1;
                    continue;
                }
            };
            let Some(issue) = mapped(self.tx, "issue", int(row, "issue_id"))? else {
                self.report.note(format!(
                    "A comment on an issue that was left out (Forgejo comment {id})."
                ));
                continue;
            };
            if mapped(self.tx, "comment", id)?.is_none() {
                let (poster_id, poster_name) = self.poster(row, "poster_id")?;
                self.tx.execute(
                    "INSERT INTO issue_comments (issue_id, poster_id, poster_name, body, created, updated)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![
                        issue,
                        poster_id,
                        poster_name,
                        body,
                        time(row, "created_unix"),
                        time(row, "updated_unix"),
                    ],
                )?;
                remember(self.tx, "comment", id, self.tx.last_insert_rowid())?;
            }
            self.report.count("comment");
        }
        let event_total: usize = events.values().sum();
        if event_total > 0 {
            self.report.note(format!(
                "{event_total} timeline entries (state changes, label and assignee changes, \
                 references) were not carried over; the issues' current state was. They are in \
                 the database dump."
            ));
        }
        Ok(())
    }

    /// Which labels and assignees each imported issue has.
    pub(super) fn issue_links(&mut self) -> anyhow::Result<()> {
        for row in &self.tables["issue_label"] {
            let (Some(issue), Some(label)) = (
                mapped(self.tx, "issue", int(row, "issue_id"))?,
                mapped(self.tx, "label", int(row, "label_id"))?,
            ) else {
                self.report.note(format!(
                    "A label on an issue, one of which was left out (Forgejo row {}).",
                    int(row, "id")
                ));
                continue;
            };
            self.tx.execute(
                "INSERT OR IGNORE INTO issue_labels (issue_id, label_id) VALUES (?1, ?2)",
                params![issue, label],
            )?;
            self.report.count("issue_label");
        }
        for row in &self.tables["issue_assignees"] {
            let (Some(issue), Some(user)) = (
                mapped(self.tx, "issue", int(row, "issue_id"))?,
                mapped(self.tx, "user", int(row, "assignee_id"))?,
            ) else {
                self.report.note(format!(
                    "An assignee of an issue, one of which was left out (Forgejo row {}).",
                    int(row, "id")
                ));
                continue;
            };
            self.tx.execute(
                "INSERT OR IGNORE INTO issue_assignees (issue_id, user_id) VALUES (?1, ?2)",
                params![issue, user],
            )?;
            self.report.count("issue_assignees");
        }
        Ok(())
    }
}
