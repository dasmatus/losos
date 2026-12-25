//! A card, and the issue it becomes or moves.

use crate::tracker::records::{Change, NewTicket, Ticket};
use crate::tracker::Day;
use crate::tracker::Patch;
use alloc::string::String;
use alloc::vec::Vec;

/// A card as the cloud kept it, its times in Unix seconds.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(id, column_id, title, link, created, updated, done_at), build)]
pub struct Card {
    id: i64,
    column_id: i64,
    position: i64,
    title: String,
    description: String,
    due: Option<i64>,
    /// The repository (`owner/name`) and number of the issue it stood for.
    link: Option<(String, i64)>,
    archived: bool,
    created: i64,
    updated: i64,
    done_at: Option<i64>,
}

impl Card {
    /// The issue's place in the manual order, in the order of the cards.
    #[must_use]
    pub fn sort(&self) -> f64 {
        let high = i32::try_from(self.position >> 32).unwrap_or(0);
        let low = u32::try_from(self.position & 0xFFFF_FFFF).unwrap_or(0);
        (f64::from(high) * 4_294_967_296.0 + f64::from(low)) * 1024.0
    }

    /// A card put away in a column that was not done was dropped.
    #[must_use]
    pub fn dropped(&self, category: &str) -> bool {
        self.archived && category != "done"
    }

    /// The issue made for the card. The first of `people` is given it.
    #[must_use]
    pub fn issue(&self, state_id: i64, people: &[i64], labels: Vec<i64>) -> NewTicket {
        NewTicket::default()
            .with_title(self.title.clone())
            .with_body(self.description.clone())
            .with_state_id(Some(state_id))
            .with_assignee_id(people.first().copied())
            .with_labels(labels)
            .with_due(self.due.map(Day::of))
    }

    /// What the card does to the issue it stood for: the issue moves where
    /// the card was, when it is of the same project, and gets the card's
    /// due date when it has none.
    #[must_use]
    pub fn moves(&self, ticket: &Ticket, project_id: i64, state_id: i64) -> Change {
        Change::default()
            .with_state_id((ticket.project_id() == project_id).then_some(state_id))
            .with_sort(Some(self.sort()))
            .with_due(
                self.due
                    .filter(|_| ticket.due().is_none())
                    .map_or(Patch::Keep, |secs| Patch::Set(Day::of(secs))),
            )
    }
}

#[cfg(test)]
mod tests;
