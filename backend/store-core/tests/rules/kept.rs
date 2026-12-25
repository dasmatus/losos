//! When a shelf is read again and which one makes room.

use std::collections::BTreeMap;
use std::time::Duration;

use losos_store_core::{Kept, Look, Shelf};

#[test]
fn a_shelf_is_read_again_by_its_age() {
    let ended = Duration::from_secs(90);
    let read = |failed| Kept {
        failed,
        ended: Some(ended),
        ..Kept::default()
    };
    let after = |minutes| ended + Duration::from_mins(minutes);
    assert!(!read(false).is_due(after(5 * 60), Look::Now));
    assert!(read(false).is_due(after(6 * 60), Look::Now));
    assert!(!read(false).is_due(after(1), Look::Again));
    assert!(!read(true).is_due(after(9), Look::Now));
    assert!(read(true).is_due(after(10), Look::Now));
    assert!(read(true).is_due(ended, Look::Again));

    let lost = Kept {
        reading: Some(ended),
        ..Kept::default()
    };
    assert!(!lost.is_due(after(4), Look::Now));
    assert!(lost.shown(after(4)).slow);
    assert!(lost.is_due(after(5), Look::Now));
}

#[test]
fn what_is_kept_is_bounded() {
    let mut kept = BTreeMap::new();
    kept.insert(Shelf::Mcps, Kept::default());
    for number in 0..60 {
        Kept::make_room(&mut kept);
        kept.insert(Shelf::Skills(format!("someone/{number}")), Kept::default());
    }
    assert_eq!(kept.len(), 48);
    assert!(kept.contains_key(&Shelf::Mcps));
}

#[test]
fn a_failed_read_keeps_the_rows_of_the_one_before() {
    let mut kept = Kept::default();
    kept.end(Duration::from_secs(1), Some(Vec::new()));
    kept.end(Duration::from_secs(2), None);
    let shown = kept.shown(Duration::from_secs(3));
    assert!(shown.failed && !shown.reading);
    assert_eq!(shown.items, Some(Vec::new()));
}
