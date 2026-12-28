use super::*;
use alloc::vec;

#[test]
fn five_hundred_at_a_time() {
    let bulk = |count| BulkChange {
        keys: vec!["LOS-1".into(); count],
        change: IssueFields::default(),
    };
    assert_eq!(bulk(500).check(), Ok(()));
    assert_eq!(
        bulk(501).check(),
        Err(Refusal::bad("At most 500 issues at a time."))
    );
}
