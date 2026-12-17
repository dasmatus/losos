//! The plain fields of a change: priority, estimate, assignee, due date
//! and order.

use super::change::Apply;
use super::{login_of, record, subscribe_tx, Change};
use crate::cloud::convert::Index;
use rusqlite::params;
use serde_json::json;

impl Apply<'_, '_> {
    /// A priority, 0 to 4.
    pub(super) fn priority(&mut self, change: &Change) -> anyhow::Result<()> {
        let (tx, id, actor, at, old) = (self.tx, self.id, self.actor, &self.at, &self.old);
        if let Some(p) = change.priority {
            if !(0..=4).contains(&p) {
                anyhow::bail!("a priority is 0 to 4");
            }
            if p != old.priority {
                tx.execute(
                    "UPDATE tickets SET priority = ?2 WHERE id = ?1",
                    params![id, p],
                )?;
                record(
                    tx,
                    id,
                    actor,
                    "priority",
                    &json!({ "from": super::super::PRIORITIES[old.priority.index()], "to": super::super::PRIORITIES[p.index()] }),
                    at,
                )?;
                self.changed.push("priority".to_string());
            }
        }
        Ok(())
    }

    /// An estimate, or none.
    pub(super) fn estimate(&mut self, change: &Change) -> anyhow::Result<()> {
        let (tx, id, actor, at, old) = (self.tx, self.id, self.actor, &self.at, &self.old);
        if let Some(e) = change.estimate {
            if e != old.estimate {
                tx.execute(
                    "UPDATE tickets SET estimate = ?2 WHERE id = ?1",
                    params![id, e],
                )?;
                record(
                    tx,
                    id,
                    actor,
                    "estimate",
                    &json!({ "from": old.estimate, "to": e }),
                    at,
                )?;
                self.changed.push("estimate".to_string());
            }
        }
        Ok(())
    }

    /// Someone to do it, who is told, or nobody.
    pub(super) fn assignee(&mut self, change: &Change) -> anyhow::Result<()> {
        let (tx, id, actor, at, old) = (self.tx, self.id, self.actor, &self.at, &self.old);
        if let Some(a) = change.assignee_id {
            if a != old.assignee_id {
                tx.execute(
                    "UPDATE tickets SET assignee_id = ?2 WHERE id = ?1",
                    params![id, a],
                )?;
                let detail =
                    json!({ "from": login_of(tx, old.assignee_id)?, "to": login_of(tx, a)? });
                record(tx, id, actor, "assignee", &detail, at)?;
                if let Some(a) = a {
                    subscribe_tx(tx, id, a)?;
                    if Some(a) != actor.id {
                        tx.execute(
                            "INSERT INTO inbox (user_id, ticket_id, kind, actor_name, detail, created)
                             VALUES (?1, ?2, 'assigned', ?3, ?4, ?5)",
                            params![a, id, actor.name, detail.to_string(), at],
                        )?;
                    }
                }
                self.changed.push("assignee".to_string());
            }
        }
        Ok(())
    }

    /// A due date, `YYYY-MM-DD`, or none.
    pub(super) fn due(&mut self, change: &Change) -> anyhow::Result<()> {
        let (tx, id, actor, at, old) = (self.tx, self.id, self.actor, &self.at, &self.old);
        if let Some(d) = &change.due {
            if let Some(d) = d {
                if !super::super::valid_date(d) {
                    anyhow::bail!("a due date is YYYY-MM-DD");
                }
            }
            if *d != old.due {
                tx.execute("UPDATE tickets SET due = ?2 WHERE id = ?1", params![id, d])?;
                record(
                    tx,
                    id,
                    actor,
                    "due",
                    &json!({ "from": old.due, "to": d }),
                    at,
                )?;
                self.changed.push("due".to_string());
            }
        }
        Ok(())
    }

    /// A place in a manual order; not news on its own.
    pub(super) fn sort(&mut self, change: &Change) -> anyhow::Result<()> {
        let (tx, id) = (self.tx, self.id);
        if let Some(s) = change.sort {
            if s.is_finite() {
                tx.execute("UPDATE tickets SET sort = ?2 WHERE id = ?1", params![id, s])?;
                self.touch = true;
            }
        }
        Ok(())
    }
}
