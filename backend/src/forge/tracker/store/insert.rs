//! The two halves of a new issue beside its row: its number, and who
//! hears of it.

use super::{mentioned, next_number, subscribe_tx, Actor, Audience, NewTicket};
use crate::forge::now;
use losos_db::{params, Transaction};

/// A new issue's number, issue id (when it has a repository's) and time.
type Numbered = (i64, Option<i64>, String);

/// The steps of `insert_ticket`.
pub(super) struct Insert;

impl Insert {
    /// The number the issue takes, kept from `adopted` or the project's next.
    pub(super) fn number(
        tx: &Transaction<'_>,
        project_id: i64,
        new: &NewTicket,
        actor: &Actor,
        adopted: Option<(i64, i64, &str)>,
    ) -> anyhow::Result<Numbered> {
        Ok(if let Some((number, issue_id, at)) = adopted {
            tx.execute(
                "UPDATE projects SET next_number = MAX(next_number, ?2 + 1) WHERE id = ?1",
                params![project_id, number],
            )?;
            (number, Some(issue_id), at.to_string())
        } else {
            let at = now();
            let number = next_number(tx, project_id)?;
            match new.repo_id() {
                // One number for both, so LOS-12 is #12 of the repository:
                // the larger of the two that are free, the other skipping.
                Some(repo_id) => {
                    let free: i64 = tx.query_row(
                        "SELECT COALESCE(MAX(number), 0) + 1 FROM issues WHERE repo_id = ?1",
                        [repo_id],
                        |r| r.get(0),
                    )?;
                    let n = number.max(free);
                    tx.execute(
                        "UPDATE projects SET next_number = MAX(next_number, ?2 + 1) WHERE id = ?1",
                        params![project_id, n],
                    )?;
                    tx.execute(
                        "INSERT INTO issues (repo_id, number, poster_id, poster_name, title, body, created, updated)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7)",
                        params![repo_id, n, actor.id(), actor.name(), new.title(), new.body(), at],
                    )?;
                    (n, Some(tx.last_insert_rowid()), at)
                }
                None => (number, None, at),
            }
        })
    }

    /// Subscriptions and inbox lines for the assignee and those mentioned.
    pub(super) fn notify(
        tx: &Transaction<'_>,
        id: i64,
        new: &NewTicket,
        actor: &Actor,
        adopted: bool,
        at: &str,
    ) -> anyhow::Result<()> {
        let mentions = mentioned(tx, new.body())?;
        if !adopted {
            if let Some(a) = new.assignee_id() {
                subscribe_tx(tx, id, a)?;
                if Some(a) != actor.id() {
                    tx.execute(
                        "INSERT INTO inbox (user_id, ticket_id, kind, actor_name, detail, created)
                         VALUES (?1, ?2, 'assigned', ?3, '{}', ?4)",
                        params![a, id, actor.name(), at],
                    )?;
                }
            }
            for (uid, _) in &mentions {
                subscribe_tx(tx, id, *uid)?;
                if Audience::hears_mention(*uid, actor.id(), new.assignee_id()) {
                    tx.execute(
                        "INSERT INTO inbox (user_id, ticket_id, kind, actor_name, detail, created)
                         VALUES (?1, ?2, 'mention', ?3, '{}', ?4)",
                        params![uid, id, actor.name(), at],
                    )?;
                }
            }
        } else if let Some(a) = new.assignee_id() {
            subscribe_tx(tx, id, a)?;
        }
        Ok(())
    }
}
