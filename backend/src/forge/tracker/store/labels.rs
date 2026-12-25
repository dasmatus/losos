//! The labels of an issue.

use super::Label;
use losos_db::Connection;
use std::collections::HashMap;

/// The labels of an issue.
pub(super) struct Labels;

impl Labels {
    pub(super) fn labels_of(
        conn: &Connection,
        ticket_ids: &[i64],
    ) -> anyhow::Result<HashMap<i64, Vec<Label>>> {
        let mut out: HashMap<i64, Vec<Label>> = HashMap::new();
        if ticket_ids.is_empty() {
            return Ok(out);
        }
        let mut stmt = conn.prepare(
            "SELECT tl.ticket_id, l.id, l.name, l.color, l.description FROM ticket_labels tl
             JOIN project_labels l ON l.id = tl.label_id ORDER BY l.name",
        )?;
        let wanted: std::collections::HashSet<i64> = ticket_ids.iter().copied().collect();
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                Label::build()
                    .id(r.get(1)?)
                    .name(r.get(2)?)
                    .color(r.get(3)?)
                    .description(r.get(4)?)
                    .done(),
            ))
        })?;
        for row in rows {
            let (t, l) = row?;
            if wanted.contains(&t) {
                out.entry(t).or_default().push(l);
            }
        }
        Ok(out)
    }
}
