use super::Some as Test;
use crate::{Side, Stamp, Verdict};
use std::prelude::v1::*;

#[test]
fn a_change_nobody_else_made_is_taken() {
    let (old, new) = (Test::file(1, 9), Test::file(2, 5));
    for side in [Side::Edge, Side::Worker] {
        // Also one with an older time, as `tar` and `touch` make them.
        assert_eq!(
            side.settle(Some(&old), Some(&old), Some(&old), Some(&new)),
            Verdict::Take
        );
        assert_eq!(
            side.settle(Some(&old), Some(&old), Some(&old), None),
            Verdict::Take
        );
        assert_eq!(side.settle(None, None, None, Some(&new)), Verdict::Take);
        assert_eq!(
            side.settle(Some(&new), None, None, Some(&new)),
            Verdict::Same
        );
        assert_eq!(
            side.settle(None, Some(&old), Some(&old), None),
            Verdict::Same
        );
    }
}

#[test]
fn a_newer_change_of_ones_own_is_kept_and_sent() {
    let (old, mine, theirs) = (Test::file(1, 1), Test::file(2, 9), Test::file(3, 5));
    let verdict = Side::Worker.settle(Some(&mine), Some(&old), Some(&old), Some(&theirs));
    assert_eq!(verdict, Verdict::Send);
    let verdict = Side::Edge.settle(Some(&theirs), Some(&old), Some(&old), Some(&mine));
    assert_eq!(verdict, Verdict::Take);
}

/// Both ends changed a path at once and both have sent it: each has its own
/// stamp as known, and the other's still names the old one as its base.
#[test]
fn two_changes_that_cross_leave_both_ends_alike() {
    let old = Test::file(1, 1);
    let candidates = [
        Some(Test::file(2, 8)),
        Some(Test::file(3, 8)),
        Some(Test::file(4, 9)),
        Some(Test::folder()),
        Some(Test::link("x")),
        None,
    ];
    let end = |side: Side, own: &Option<Stamp>, other: &Option<Stamp>| {
        let (own, other) = (own.as_ref(), other.as_ref());
        match side.settle(own, own, Some(&old), other) {
            Verdict::Take | Verdict::Same => other.cloned(),
            Verdict::Keep => own.cloned(),
            Verdict::Send => std::panic!("it was sent already"),
        }
    };
    for edge in &candidates {
        for worker in &candidates {
            let at_edge = end(Side::Edge, edge, worker);
            let at_worker = end(Side::Worker, worker, edge);
            assert_eq!(at_edge, at_worker, "{edge:?} and {worker:?}");
            if edge.is_some() || worker.is_some() {
                assert!(at_edge.is_some(), "a file wins over its deletion");
            }
        }
    }
}
