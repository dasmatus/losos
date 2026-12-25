//! What an import of the boards did.

use super::{Board, Card};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use serde::Serialize;

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub boards: usize,
    pub projects: Vec<String>,
    pub cards: usize,
    /// Cards that were a repository's issue, which moved instead.
    pub linked: usize,
    pub comments: usize,
    pub skipped: Vec<String>,
}

impl Report {
    /// A board whose project somebody deleted since.
    pub fn skip_board(&mut self, board: &Board) {
        self.skipped.push(format!(
            "board {} ({}): its project is gone",
            board.id, board.title
        ));
    }

    /// A card of a column that found no state.
    pub fn skip_card(&mut self, card: &Card) {
        self.skipped.push(format!(
            "card {} ({}): its column has no state",
            card.id, card.title
        ));
    }
}
