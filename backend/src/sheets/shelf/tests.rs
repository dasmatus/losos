//! Which workbooks stay open, and which are let go.

use super::*;
use crate::sheets::store::create_workbook;

#[test]
fn a_workbook_stays_open_until_others_push_it_out() {
    let dir = tempfile::tempdir().unwrap();
    let shelf = Shelf::from(dir.path().to_path_buf());
    let ids: Vec<String> = (0..=Kept::Most as usize)
        .map(|n| {
            create_workbook(&shelf, &format!("Book {n}"))
                .unwrap()
                .into_id()
        })
        .collect();
    for id in &ids[..Kept::Most as usize] {
        shelf.open(id).unwrap();
    }
    // Used again, so the second one is now the oldest.
    shelf.open(&ids[0]).unwrap();
    shelf.open(ids.last().unwrap()).unwrap();
    let kept: Vec<String> = shelf.kept().iter().map(|(id, _)| id.clone()).collect();
    assert_eq!(kept.len(), Kept::Most as usize);
    assert!(kept.contains(&ids[0]));
    assert!(!kept.contains(&ids[1]));
}

#[test]
fn a_workbook_that_is_gone_is_let_go() {
    let dir = tempfile::tempdir().unwrap();
    let shelf = Shelf::from(dir.path().to_path_buf());
    let id = create_workbook(&shelf, "Gone").unwrap().into_id();
    shelf.open(&id).unwrap();
    std::fs::remove_file(dir.path().join(format!("{id}.db"))).unwrap();
    assert!(shelf.open(&id).is_err());
    assert_eq!(shelf.kept().len(), 0);
}
