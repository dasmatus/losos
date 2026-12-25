//! The parts of a change that point elsewhere: cycle, parent, due date,
//! order and labels, and the change's end.

use super::change::Apply;
use super::{record, sync_issue_row, Change, Detail, LabelSteps, Refused};
use losos_db::{params, OptionalExtension};

impl Apply<'_, '_> {
    /// A cycle of the same project, or none.
    pub(super) fn cycle(&mut self, change: &Change) -> anyhow::Result<()> {
        let (tx, id, actor, at, old) = (self.tx(), self.id(), self.actor(), self.at(), self.old());
        if !change.cycle_id().is_kept() {
            let cy = change.cycle_id().value().copied();
            if cy != old.cycle_id() {
                if let Some(cy) = cy {
                    let p: i64 =
                        tx.query_row("SELECT project_id FROM cycles WHERE id = ?1", [cy], |r| {
                            r.get(0)
                        })?;
                    if p != old.project_id() {
                        return Err(Refused::Cycle.into());
                    }
                }
                tx.execute(
                    "UPDATE tickets SET cycle_id = ?2 WHERE id = ?1",
                    params![id, cy],
                )?;
                let name = |cid: Option<i64>| -> losos_db::Result<Option<String>> {
                    cid.map(|cid| {
                        tx.query_row(
                            "SELECT CASE name WHEN '' THEN 'Cycle ' || number ELSE name END FROM cycles WHERE id = ?1",
                            [cid],
                            |r| r.get(0),
                        )
                    })
                    .transpose()
                };
                record(
                    tx,
                    id,
                    actor,
                    "cycle",
                    &Detail::moved(name(old.cycle_id())?, name(cy)?),
                    at,
                )?;
                self.changed_mut().push("cycle".to_string());
            }
        }
        Ok(())
    }

    /// A parent issue, never one below this one.
    pub(super) fn parent(&mut self, change: &Change) -> anyhow::Result<()> {
        let (tx, id, actor, at, old) = (self.tx(), self.id(), self.actor(), self.at(), self.old());
        if !change.parent_id().is_kept() {
            let p = change.parent_id().value().copied();
            if p != old.parent_id() {
                if let Some(p) = p {
                    // No issue may end up its own ancestor.
                    let mut at_id = Some(p);
                    while let Some(cur) = at_id {
                        if cur == id {
                            return Err(Refused::UnderItself.into());
                        }
                        at_id = tx
                            .query_row("SELECT parent_id FROM tickets WHERE id = ?1", [cur], |r| {
                                r.get(0)
                            })
                            .optional()?
                            .flatten();
                    }
                }
                tx.execute(
                    "UPDATE tickets SET parent_id = ?2 WHERE id = ?1",
                    params![id, p],
                )?;
                let key = |tid: Option<i64>| -> losos_db::Result<Option<String>> {
                    tid.map(|tid| {
                        tx.query_row(
                            "SELECT pp.key || '-' || t.number FROM tickets t JOIN projects pp ON pp.id = t.project_id
                             WHERE t.id = ?1",
                            [tid],
                            |r| r.get(0),
                        )
                    })
                    .transpose()
                };
                record(
                    tx,
                    id,
                    actor,
                    "parent",
                    &Detail::moved(key(old.parent_id())?, key(p)?),
                    at,
                )?;
                self.changed_mut().push("parent".to_string());
            }
        }
        Ok(())
    }

    /// Labels set, added and taken off, each one recorded.
    pub(super) fn labels(&mut self, change: &Change) -> anyhow::Result<()> {
        let (tx, id, actor, at, old) = (self.tx(), self.id(), self.actor(), self.at(), self.old());
        let current: Vec<i64> = {
            let mut stmt = tx.prepare("SELECT label_id FROM ticket_labels WHERE ticket_id = ?1")?;
            let rows = stmt.query_map([id], |r| r.get(0))?;
            rows.collect::<Result<_, _>>()?
        };
        let steps = LabelSteps::of(change, &current);
        let label_name = |lid: i64| -> losos_db::Result<String> {
            tx.query_row(
                "SELECT name FROM project_labels WHERE id = ?1",
                [lid],
                |r| r.get(0),
            )
        };
        let mut news = Vec::new();
        for l in steps.added() {
            let p: i64 = tx.query_row(
                "SELECT project_id FROM project_labels WHERE id = ?1",
                [l],
                |r| r.get(0),
            )?;
            if p != old.project_id() {
                return Err(Refused::Label.into());
            }
            tx.execute(
                "INSERT OR IGNORE INTO ticket_labels (ticket_id, label_id) VALUES (?1, ?2)",
                params![id, l],
            )?;
            record(
                tx,
                id,
                actor,
                "label_added",
                &Detail::label(&label_name(*l)?),
                at,
            )?;
            news.push("labels".to_string());
        }
        for l in steps.removed() {
            record(
                tx,
                id,
                actor,
                "label_removed",
                &Detail::label(&label_name(*l)?),
                at,
            )?;
            tx.execute(
                "DELETE FROM ticket_labels WHERE ticket_id = ?1 AND label_id = ?2",
                params![id, l],
            )?;
            news.push("labels".to_string());
        }
        self.changed_mut().append(&mut news);
        Ok(())
    }

    /// The change's end: `updated` moves only for news.
    pub(super) fn finish(mut self) -> anyhow::Result<Vec<String>> {
        self.changed_mut().dedup();
        let (tx, id, at) = (self.tx(), self.id(), self.at());
        if !self.changed().is_empty() || self.touch() {
            // A reorder alone is not news; it does not move `updated`.
            if !self.changed().is_empty() {
                tx.execute(
                    "UPDATE tickets SET updated = ?2 WHERE id = ?1",
                    params![id, at],
                )?;
            }
            sync_issue_row(tx, id)?;
        }
        Ok(self.changed().clone())
    }
}
