//! The ratchet: counts may fall, never rise, never appear.

use std::collections::BTreeMap;

use crate::baseline::{Baseline, Counts, Verdict};
use crate::rule::Rule;

fn recorded() -> Baseline {
    let mut baseline = Baseline::default();
    let counts = Counts::from([("constant".to_owned(), 2), ("free-function".to_owned(), 1)]);
    baseline.baseline_mut().insert("old.rs".to_owned(), counts);
    baseline
}

#[test]
fn verdicts_follow_the_record() {
    let baseline = recorded();
    assert_eq!(baseline.verdict("old.rs", Rule::Constant, 2), Verdict::Kept);
    assert_eq!(
        baseline.verdict("old.rs", Rule::Constant, 3),
        Verdict::Grew { was: 2 }
    );
    assert_eq!(
        baseline.verdict("old.rs", Rule::Constant, 1),
        Verdict::Fell { was: 2 }
    );
    assert_eq!(
        baseline.verdict("old.rs", Rule::ShortName, 1),
        Verdict::Grew { was: 0 }
    );
    assert_eq!(baseline.verdict("new.rs", Rule::Constant, 1), Verdict::New);
    assert_eq!(baseline.verdict("new.rs", Rule::Constant, 0), Verdict::Kept);
}

#[test]
fn lowering_never_raises_or_adds() {
    let mut baseline = recorded();
    let found = BTreeMap::from([
        (
            "old.rs".to_owned(),
            Counts::from([("constant".to_owned(), 5)]),
        ),
        (
            "new.rs".to_owned(),
            Counts::from([("constant".to_owned(), 1)]),
        ),
    ]);
    assert_eq!(baseline.lower(&found), 0);
    assert_eq!(
        baseline.baseline()["old.rs"],
        Counts::from([("constant".to_owned(), 2)])
    );
    assert!(!baseline.baseline().contains_key("new.rs"));
    assert_eq!(baseline.lower(&BTreeMap::new()), 1);
    assert!(baseline.baseline().is_empty());
}
