//! What an import of the boards did.

use super::{Board, Card};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use serde::Serialize;

#[derive(Debug, Default, Serialize, losos_fields::Fields)]
#[fields(
    get(boards, projects, cards, linked, comments),
    edit(boards, projects, cards, linked, comments)
)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    boards: usize,
    projects: Vec<String>,
    cards: usize,
    /// Cards that were a repository's issue, which moved instead.
    linked: usize,
    comments: usize,
    skipped: Vec<String>,
}

impl Report {
    /// A board whose project somebody deleted since.
    pub fn skip_board(&mut self, board: &Board) {
        self.skipped.push(format!(
            "board {} ({}): its project is gone",
            board.id(),
            board.title()
        ));
    }

    /// A card of a column that found no state.
    pub fn skip_card(&mut self, card: &Card) {
        self.skipped.push(format!(
            "card {} ({}): its column has no state",
            card.id(),
            card.title()
        ));
    }
}
