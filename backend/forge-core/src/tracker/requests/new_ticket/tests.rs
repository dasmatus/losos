use super::*;
use alloc::vec;

#[test]
fn what_was_not_asked_for_is_empty() {
    let change = Change {
        title: Some("Disk".into()),
        assignee_id: Some(None),
        due: Some(Some("2026-11-01".into())),
        labels: Some(vec![1]),
        add_labels: vec![2],
        ..Change::default()
    };
    let new = NewTicket::from_change(change, Some(7));
    assert_eq!((new.title.as_str(), new.body.as_str()), ("Disk", ""));
    assert_eq!((new.assignee_id, new.priority), (None, 0));
    assert_eq!(new.due.as_deref(), Some("2026-11-01"));
    assert_eq!((new.labels, new.repo_id), (vec![1, 2], Some(7)));
}
