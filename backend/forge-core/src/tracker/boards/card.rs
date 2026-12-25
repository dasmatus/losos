//! A card, and the issue it becomes or moves.

use crate::tracker::records::{Change, NewTicket, Ticket};
use crate::tracker::Day;
use alloc::string::String;
use alloc::vec::Vec;

/// A card as the cloud kept it, its times in Unix seconds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    pub id: i64,
    pub column_id: i64,
    pub position: i64,
    pub title: String,
    pub description: String,
    pub due: Option<i64>,
    /// The repository (`owner/name`) and number of the issue it stood for.
    pub link: Option<(String, i64)>,
    pub archived: bool,
    pub created: i64,
    pub updated: i64,
    pub done_at: Option<i64>,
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
        NewTicket {
            title: self.title.clone(),
            body: self.description.clone(),
            state_id: Some(state_id),
            assignee_id: people.first().copied(),
            labels,
            due: self.due.map(Day::of),
            ..NewTicket::default()
        }
    }

    /// What the card does to the issue it stood for: the issue moves where
    /// the card was, when it is of the same project, and gets the card's
    /// due date when it has none.
    #[must_use]
    pub fn moves(&self, ticket: &Ticket, project_id: i64, state_id: i64) -> Change {
        Change {
            state_id: (ticket.project_id == project_id).then_some(state_id),
            sort: Some(self.sort()),
            due: self
                .due
                .map(|secs| Some(Day::of(secs)))
                .filter(|_| ticket.due.is_none()),
            ..Change::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(position: i64) -> Card {
        Card {
            id: 1,
            column_id: 10,
            position,
            title: "Plant tomatoes".into(),
            description: "After the frost.".into(),
            due: Some(1_762_000_000),
            link: None,
            archived: true,
            created: 0,
            updated: 0,
            done_at: None,
        }
    }

    #[test]
    fn a_card_is_an_issue_with_its_place_people_and_day() {
        let issue = card(0).issue(3, &[7, 8], Vec::new());
        assert_eq!(issue.title, "Plant tomatoes");
        assert_eq!((issue.state_id, issue.assignee_id), (Some(3), Some(7)));
        assert_eq!(issue.due.as_deref(), Some("2025-11-01"));
        assert_eq!(card(3).sort().to_bits(), 3072.0f64.to_bits());
        assert_eq!(card(-2).sort().to_bits(), (-2048.0f64).to_bits());
    }

    #[test]
    fn only_an_unfinished_card_put_away_was_dropped() {
        assert!(card(0).dropped("started"));
        assert!(!card(0).dropped("done"));
        let kept = Card {
            archived: false,
            ..card(0)
        };
        assert!(!kept.dropped("started"));
    }
}
