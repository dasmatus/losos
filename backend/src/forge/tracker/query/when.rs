//! The half of a filter about time and place: cycle, parent, due date and
//! the words searched for.

use super::{words_in, Context, Filter};
use crate::forge::tracker::store::Ticket;

impl Filter {
    /// Whether `ticket` is in the cycle, under the parent, due when, and holds
    /// the words the filter asks for.
    pub(super) fn matches_when(&self, ticket: &Ticket, cx: &Context<'_>) -> bool {
        if !self.cycle.is_empty() {
            let hit = self.cycle.iter().any(|c| match c.as_str() {
                "none" => ticket.cycle_id.is_none(),
                "current" => ticket.cycle_id.is_some_and(|id| {
                    cx.cycles.iter().any(|cy| {
                        cy.id == id
                            && cy.starts.as_str() <= cx.today
                            && cx.today <= cy.ends.as_str()
                    })
                }),
                id => id.parse::<i64>().ok() == ticket.cycle_id,
            });
            if !hit {
                return false;
            }
        }
        let parent_ok = match self.parent.as_deref() {
            None => true,
            Some("none") => ticket.parent_id.is_none(),
            Some(key) => ticket
                .parent_key
                .as_deref()
                .is_some_and(|k| k.eq_ignore_ascii_case(key)),
        };
        if !parent_ok {
            return false;
        }
        match self.due.as_deref() {
            Some("any") => {
                if ticket.due.is_none() {
                    return false;
                }
            }
            Some("overdue") => {
                if ticket.due.as_deref().is_none_or(|d| d >= cx.today)
                    || ticket.state.category.closed()
                {
                    return false;
                }
            }
            Some("week") => {
                let end = chrono::NaiveDate::parse_from_str(cx.today, "%Y-%m-%d")
                    .map(|d| {
                        (d + chrono::Duration::days(7))
                            .format("%Y-%m-%d")
                            .to_string()
                    })
                    .unwrap_or_default();
                if !ticket
                    .due
                    .as_deref()
                    .is_some_and(|d| d >= cx.today && d <= end.as_str())
                {
                    return false;
                }
            }
            None | Some("" | _) => {}
        }
        if let Some(q) = &self.q {
            let q = q.trim();
            if !(ticket.key.eq_ignore_ascii_case(q) || words_in(q, ticket)) {
                return false;
            }
        }
        true
    }
}
