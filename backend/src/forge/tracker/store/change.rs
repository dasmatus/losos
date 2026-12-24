//! One change to an issue, field by field, each recorded on its timeline.

use super::{mentioned, notify, record, state_of, subscribe_tx, Actor, Change};
use losos_db::{params, Transaction};
use serde_json::json;

/// The issue as it was before the change.
pub(super) struct Old {
    pub(super) title: String,
    pub(super) body: String,
    pub(super) state_id: i64,
    pub(super) priority: i64,
    pub(super) estimate: Option<i64>,
    pub(super) assignee_id: Option<i64>,
    pub(super) cycle_id: Option<i64>,
    pub(super) parent_id: Option<i64>,
    pub(super) due: Option<String>,
    pub(super) project_id: i64,
}

impl Old {
    pub(super) fn read(tx: &Transaction<'_>, id: i64) -> losos_db::Result<Old> {
        tx.query_row(
            "SELECT title, body, state_id, priority, estimate, assignee_id, cycle_id, parent_id, due, project_id
             FROM tickets WHERE id = ?1",
            [id],
            |r| {
                Ok(Old {
                    title: r.get(0)?,
                    body: r.get(1)?,
                    state_id: r.get(2)?,
                    priority: r.get(3)?,
                    estimate: r.get(4)?,
                    assignee_id: r.get(5)?,
                    cycle_id: r.get(6)?,
                    parent_id: r.get(7)?,
                    due: r.get(8)?,
                    project_id: r.get(9)?,
                })
            },
        )
    }
}

/// A change being applied: what it touched so far.
pub(super) struct Apply<'a, 'c> {
    pub(super) tx: &'a Transaction<'c>,
    pub(super) id: i64,
    pub(super) actor: &'a Actor,
    pub(super) at: String,
    pub(super) old: Old,
    pub(super) changed: Vec<String>,
    pub(super) touch: bool,
}

impl Apply<'_, '_> {
    /// A new title.
    pub(super) fn title(&mut self, change: &Change) -> anyhow::Result<()> {
        let (tx, id, actor, at, old) = (self.tx, self.id, self.actor, &self.at, &self.old);
        if let Some(t) = &change.title {
            if *t != old.title {
                tx.execute(
                    "UPDATE tickets SET title = ?2 WHERE id = ?1",
                    params![id, t],
                )?;
                record(
                    tx,
                    id,
                    actor,
                    "title",
                    &json!({ "from": old.title, "to": t }),
                    at,
                )?;
                self.changed.push("title".to_string());
            }
        }
        Ok(())
    }

    /// A new description; who it newly mentions is told.
    pub(super) fn body(&mut self, change: &Change) -> anyhow::Result<()> {
        let (tx, id, actor, at, old) = (self.tx, self.id, self.actor, &self.at, &self.old);
        if let Some(b) = &change.body {
            if *b != old.body {
                tx.execute("UPDATE tickets SET body = ?2 WHERE id = ?1", params![id, b])?;
                record(tx, id, actor, "description", &json!({}), at)?;
                self.changed.push("body".to_string());
                let before = super::super::refs::mentions(&old.body);
                for (uid, login) in mentioned(tx, b)? {
                    if before.contains(&login) {
                        continue;
                    }
                    subscribe_tx(tx, id, uid)?;
                    if Some(uid) != actor.id {
                        tx.execute(
                            "INSERT INTO inbox (user_id, ticket_id, kind, actor_name, detail, created)
                             VALUES (?1, ?2, 'mention', ?3, '{}', ?4)",
                            params![uid, id, actor.name, at],
                        )?;
                    }
                }
            }
        }
        Ok(())
    }

    /// A move to another state of the workflow.
    pub(super) fn state(&mut self, change: &Change) -> anyhow::Result<()> {
        let (tx, id, actor, at, old) = (self.tx, self.id, self.actor, &self.at, &self.old);
        if let Some(s) = change.state_id {
            if s != old.state_id {
                let from = state_of(tx, old.state_id)?;
                let to = state_of(tx, s)?;
                if to.project_id != old.project_id {
                    anyhow::bail!("that state is another project's");
                }
                tx.execute(
                    "UPDATE tickets SET state_id = ?2,
                         started_at = CASE WHEN ?3 = 'started' THEN COALESCE(started_at, ?4)
                                           WHEN ?3 IN ('backlog', 'unstarted') THEN NULL ELSE started_at END,
                         completed_at = CASE WHEN ?3 = 'done' THEN ?4 ELSE NULL END,
                         canceled_at = CASE WHEN ?3 = 'canceled' THEN ?4 ELSE NULL END
                     WHERE id = ?1",
                    params![id, s, to.category.as_str(), at],
                )?;
                let detail = json!({ "from": from.name, "to": to.name, "category": to.category });
                record(tx, id, actor, "state", &detail, at)?;
                notify(tx, id, actor, "state", &detail, &[], at)?;
                self.changed.push("state".to_string());
            }
        }
        Ok(())
    }
}
