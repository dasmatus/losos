use super::{NoteLimit, Notes};

#[test]
fn the_first_notes_are_kept_and_the_rest_counted() {
    let kept = NoteLimit::Kept as usize;
    let mut notes = Notes::default();
    for row in 0..kept as u64 + 5 {
        notes.cell("Data", (1, row + 2), "no");
    }
    let list = notes.into_list();
    assert_eq!(list.len(), kept + 1);
    assert_eq!(list[0].cell.as_deref(), Some("B2"));
    assert_eq!(list[kept].message, "5 more notes were left out");
}
