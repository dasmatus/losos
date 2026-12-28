use super::{RowShiftInput, SheetInput};
use alloc::string::ToString;

#[test]
fn a_row_moves_one_of_two_ways() {
    let read = |direction: &str| RowShiftInput {
        row: 1,
        direction: direction.to_string(),
    };
    assert_eq!(read("insert").inserts(), Ok(true));
    assert_eq!(read("delete").inserts(), Ok(false));
    assert!(read("up").inserts().is_err());
}

#[test]
fn a_sheet_may_change_one_thing() {
    let input: SheetInput = serde_json::from_str("{\"frozenRow\":true}").unwrap();
    assert_eq!(input.frozen_row, Some(true));
    assert!(input.name.is_none() && input.frozen_column.is_none());
}
