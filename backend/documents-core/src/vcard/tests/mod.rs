mod addresses;
mod bounds;
mod labels;
mod reading;
mod writing;

use super::{Card, Parsed};

/// The only card of a file.
fn one(file: &str) -> Card {
    let read = Parsed::read(file.as_bytes());
    assert_eq!(read.cards.len(), 1, "{read:?}");
    read.cards.into_iter().next().unwrap()
}
