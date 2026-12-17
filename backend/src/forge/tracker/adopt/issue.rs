//! One repository issue on its way into the tracker, with its labels,
//! assignees and comments.

use super::super::store::{insert_ticket, next_number, Actor, NewTicket};
use rusqlite::{params, OptionalExtension, Transaction};

/// A repository issue that is not a tracker issue yet.
pub(super) struct WaitingIssue {
    id: i64,
    number: i64,
    poster_id: Option<i64>,
    poster: String,
    title: String,
    body: String,
    closed: bool,
    created: String,
    updated: String,
    closed_at: Option<String>,
}

impl WaitingIssue {
    /// The repository's issues the tracker has not taken in, by number.
    pub(super) fn of_repo(tx: &Transaction, repo_id: i64) -> anyhow::Result<Vec<Self>> {
        let mut stmt = tx.prepare(
            "SELECT i.id, i.number, i.poster_id, COALESCE(u.login, i.poster_name), i.title, i.body,
                    i.closed, i.created, i.updated, i.closed_at
             FROM issues i LEFT JOIN users u ON u.id = i.poster_id
             WHERE i.repo_id = ?1 AND i.is_pull = 0
               AND NOT EXISTS (SELECT 1 FROM tickets t WHERE t.issue_id = i.id)
             ORDER BY i.number",
        )?;
        let rows = stmt.query_map([repo_id], |r| {
            Ok(WaitingIssue {
                id: r.get(0)?,
                number: r.get(1)?,
                poster_id: r.get(2)?,
                poster: r.get(3)?,
                title: r.get(4)?,
                body: r.get(5)?,
                closed: r.get(6)?,
                created: r.get(7)?,
                updated: r.get(8)?,
                closed_at: r.get(9)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// The issue's labels as the project's own, made where missing.
    fn label_ids(&self, tx: &Transaction, project_id: i64) -> anyhow::Result<Vec<i64>> {
        let labels: Vec<(String, String, String)> = {
            let mut stmt = tx.prepare(
                "SELECT l.name, l.color, l.description FROM issue_labels il
                 JOIN labels l ON l.id = il.label_id WHERE il.issue_id = ?1",
            )?;
            let rows = stmt.query_map([self.id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
            rows.collect::<Result<_, _>>()?
        };
        let mut label_ids = Vec::new();
        for (name, color, description) in labels {
            let color = if color.is_empty() || color.starts_with('#') {
                color
            } else {
                format!("#{color}")
            };
            tx.execute(
                "INSERT INTO project_labels (project_id, name, color, description) VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT (project_id, name) DO NOTHING",
                params![project_id, name, color, description],
            )?;
            label_ids.push(tx.query_row(
                "SELECT id FROM project_labels WHERE project_id = ?1 AND name = ?2",
                params![project_id, name],
                |r| r.get::<_, i64>(0),
            )?);
        }
        Ok(label_ids)
    }

    /// The people the issue is assigned to, by login.
    fn assignees(&self, tx: &Transaction) -> anyhow::Result<Vec<i64>> {
        let mut stmt = tx.prepare(
            "SELECT a.user_id FROM issue_assignees a JOIN users u ON u.id = a.user_id
             WHERE a.issue_id = ?1 ORDER BY u.lower_login",
        )?;
        let rows = stmt.query_map([self.id], |r| r.get(0))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// The issue as a tracker issue of `project_id`: its number where free,
    /// its first assignee, the others as subscribers, and its comments.
    pub(super) fn adopt(
        self,
        tx: &Transaction,
        project_id: i64,
        todo: i64,
        done: i64,
    ) -> anyhow::Result<()> {
        let label_ids = self.label_ids(tx, project_id)?;
        let assignees = self.assignees(tx)?;
        let taken = tx
            .query_row(
                "SELECT 1 FROM tickets WHERE project_id = ?1 AND number = ?2",
                params![project_id, self.number],
                |_| Ok(()),
            )
            .optional()?
            .is_some();
        let number = if taken {
            next_number(tx, project_id)?
        } else {
            self.number
        };
        let actor = Actor {
            id: self.poster_id,
            name: self.poster.clone(),
        };
        let id = insert_ticket(
            tx,
            project_id,
            &NewTicket {
                title: self.title.clone(),
                body: self.body.clone(),
                state_id: Some(if self.closed { done } else { todo }),
                assignee_id: assignees.first().copied(),
                labels: label_ids,
                ..NewTicket::default()
            },
            &actor,
            Some((number, self.id, &self.created)),
        )?;
        for assignee in assignees.iter().skip(1) {
            tx.execute(
                "INSERT OR IGNORE INTO ticket_subscribers (ticket_id, user_id) VALUES (?1, ?2)",
                params![id, assignee],
            )?;
        }
        tx.execute(
            "INSERT INTO ticket_comments (ticket_id, author_id, author_name, body, created, updated)
             SELECT ?1, c.poster_id, COALESCE(u.login, c.poster_name), c.body, c.created, c.updated
             FROM issue_comments c LEFT JOIN users u ON u.id = c.poster_id
             WHERE c.issue_id = ?2 ORDER BY c.created, c.id",
            params![id, self.id],
        )?;
        tx.execute(
            "UPDATE tickets SET updated = ?2,
                 completed_at = CASE WHEN completed_at IS NOT NULL THEN COALESCE(?3, completed_at) END
             WHERE id = ?1",
            params![id, self.updated, self.closed_at],
        )?;
        Ok(())
    }
}
