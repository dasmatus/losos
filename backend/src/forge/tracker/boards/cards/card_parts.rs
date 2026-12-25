//! The pieces of one card's move: its rows, its link, its state and history.

use super::super::super::store::{Project, Ticket};
use super::CardRows;
use crate::forge::db::Store;
use losos_db::{params, Connection, OptionalExtension, Transaction};
use losos_forge_core::tracker::boards::{Card, Report};
use losos_forge_core::tracker::Day;

pub(super) struct CardParts;

impl CardParts {
    /// A card's labels, assignees and comments, as the board kept them.
    pub(super) fn card_rows(cloud: &Connection, card: i64) -> anyhow::Result<CardRows> {
        let card_labels: Vec<i64> = {
            let mut stmt = cloud.prepare("SELECT label_id FROM card_label WHERE card_id = ?1")?;
            let rows = stmt.query_map([card], |r| r.get(0))?;
            rows.collect::<Result<_, _>>()?
        };
        let assignees: Vec<String> = {
            let mut stmt = cloud
                .prepare("SELECT login FROM card_assignee WHERE card_id = ?1 ORDER BY login")?;
            let rows = stmt.query_map([card], |r| r.get(0))?;
            rows.collect::<Result<_, _>>()?
        };
        let comments: Vec<(String, String, i64)> = {
            let mut stmt = cloud.prepare(
                "SELECT author, body, created FROM card_comment WHERE card_id = ?1 ORDER BY created, id",
            )?;
            let rows = stmt.query_map([card], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
            rows.collect::<Result<_, _>>()?
        };
        Ok((card_labels, assignees, comments))
    }

    /// The issue a card was linked to, if it is still there.
    pub(super) fn linked_ticket(store: &Store, card: &Card) -> anyhow::Result<Option<Ticket>> {
        Ok(match card.link() {
            Some((repo, number)) => match repo.split_once('/') {
                Some((o, n)) => match store.repo(o, n)? {
                    Some(r) => store.ticket_of_repo(r.id(), *number)?,
                    None => None,
                },
                None => None,
            },
            None => None,
        })
    }

    /// A card put away in a column that was not done was dropped: canceled.
    pub(super) fn settled_state(
        tx: &Transaction<'_>,
        project: &Project,
        card: &Card,
        mut state_id: i64,
    ) -> anyhow::Result<i64> {
        let category: String = tx.query_row(
            "SELECT category FROM workflow_states WHERE id = ?1",
            [state_id],
            |r| r.get(0),
        )?;
        if card.dropped(&category) {
            if let Some(c) = tx
                .query_row(
                    "SELECT id FROM workflow_states WHERE project_id = ?1 AND category = 'canceled'
                     ORDER BY position LIMIT 1",
                    [project.id()],
                    |r| r.get::<_, i64>(0),
                )
                .optional()?
            {
                state_id = c;
            }
        }
        Ok(state_id)
    }

    /// The card's times, extra assignees as subscribers, and its comments.
    pub(super) fn copy_history(
        tx: &Transaction<'_>,
        id: i64,
        card: &Card,
        people: &[i64],
        comments: Vec<(String, String, i64)>,
        report: &mut Report,
    ) -> anyhow::Result<()> {
        let created = Day::time(card.created());
        tx.execute(
            "UPDATE tickets SET sort = ?2, created = ?3, updated = ?4,
                 completed_at = CASE WHEN completed_at IS NOT NULL THEN COALESCE(?5, ?4) END,
                 canceled_at = CASE WHEN canceled_at IS NOT NULL THEN ?4 END
             WHERE id = ?1",
            params![
                id,
                card.sort(),
                created,
                Day::time(card.updated()),
                card.done_at().map(Day::time)
            ],
        )?;
        tx.execute(
            "UPDATE ticket_activity SET created = ?2 WHERE ticket_id = ?1 AND kind = 'created'",
            params![id, created],
        )?;
        for p in people.iter().skip(1) {
            tx.execute(
                "INSERT OR IGNORE INTO ticket_subscribers (ticket_id, user_id) VALUES (?1, ?2)",
                params![id, p],
            )?;
        }
        for (author, body, at) in comments {
            let author_id: Option<i64> = tx
                .query_row(
                    "SELECT id FROM users WHERE lower_login = ?1",
                    [author.to_lowercase()],
                    |r| r.get(0),
                )
                .optional()?;
            tx.execute(
                "INSERT INTO ticket_comments (ticket_id, author_id, author_name, body, created, updated)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
                params![id, author_id, author, body, Day::time(at)],
            )?;
            *report.comments_mut() += 1;
        }
        Ok(())
    }
}
