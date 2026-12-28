//! The half of a filter about time and place: cycle, parent, due date and
//! the words searched for.

use super::{Context, Filter};
use crate::tracker::records::Ticket;
use crate::tracker::Day;
use alloc::format;
use alloc::string::ToString;

impl Filter {
    /// Whether `ticket` is in the cycle, under the parent, due when, and holds
    /// the words the filter asks for.
    pub(super) fn matches_when(&self, ticket: &Ticket, cx: &Context<'_>) -> bool {
        if !self.cycle.is_empty() {
            let hit = self.cycle.iter().any(|c| match c.as_str() {
                "none" => ticket.cycle_id().is_none(),
                "current" => ticket.cycle_id().is_some_and(|id| {
                    cx.cycles.iter().any(|cy| {
                        cy.id() == id
                            && cy.starts().as_str() <= cx.today
                            && cx.today <= cy.ends().as_str()
                    })
                }),
                id => id.parse::<i64>().ok() == ticket.cycle_id(),
            });
            if !hit {
                return false;
            }
        }
        let parent_ok = match self.parent.as_deref() {
            None => true,
            Some("none") => ticket.parent_id().is_none(),
            Some(key) => ticket
                .parent_key()
                .as_deref()
                .is_some_and(|k| k.eq_ignore_ascii_case(key)),
        };
        if !parent_ok {
            return false;
        }
        match self.due.as_deref() {
            Some("any") => {
                if ticket.due().is_none() {
                    return false;
                }
            }
            Some("overdue") => {
                if ticket.due().as_deref().is_none_or(|d| d >= cx.today)
                    || ticket.state().category().closed()
                {
                    return false;
                }
            }
            Some("week") => {
                let end = Day::after(cx.today, 7)
                    .map_or_default(|day| day.format("%Y-%m-%d").to_string());
                if !ticket
                    .due()
                    .as_deref()
                    .is_some_and(|d| d >= cx.today && d <= end.as_str())
                {
                    return false;
                }
            }
            None | Some("" | _) => {}
        }
        if let Some(words) = &self.words {
            let words = words.trim();
            if !(ticket.key().eq_ignore_ascii_case(words) || Self::words_in(words, ticket)) {
                return false;
            }
        }
        true
    }

    /// Every word of `words` is in the title or the description.
    fn words_in(words: &str, ticket: &Ticket) -> bool {
        let hay = format!("{} {}", ticket.title(), ticket.body()).to_lowercase();
        words
            .to_lowercase()
            .split_whitespace()
            .all(|w| hay.contains(w))
    }
}
