//! Counters that reach their limit stay there, and an old head heard
//! again changes nothing.

use std::collections::BTreeMap;

use losos_hivemind::{Head, ObjectId, Order, Step, VersionVector};

#[test]
fn a_full_counter_does_not_wrap() {
    let mut clock = VersionVector(BTreeMap::from([(1, u64::MAX), (2, 5)]));
    let before = clock.clone();
    clock.bump(1);
    assert_eq!(clock.count(1), u64::MAX);
    assert_eq!(clock.total(), u64::MAX);
    assert_ne!(clock.compare(&before), Order::Before);
}

#[test]
fn a_replayed_older_head_is_ignored() {
    let old = Head {
        root: ObjectId([1; 32]),
        clock: VersionVector::first(1),
    };
    let now = old.advanced(ObjectId([2; 32]), 1);
    assert_eq!(now.next_step(&old), Step::Nothing);
    assert_eq!(old.next_step(&now), Step::Take);
}
