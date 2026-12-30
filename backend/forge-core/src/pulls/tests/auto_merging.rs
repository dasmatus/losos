use super::super::{Fit, MergeStyle, Readiness, Wait};
use crate::records::Stage;
use losos_states::State;

impl Readiness<'_> {
    /// Nothing stands in its way.
    fn clear() -> Readiness<'static> {
        Readiness::build()
            .stage(Stage::Ready)
            .fit(Fit::Merges)
            .style(MergeStyle::Merge)
            .changes_wanted(false)
            .checks_due(false)
            .checks(&[])
            .done()
    }
}

#[test]
fn it_merges_at_once_without_checks() {
    assert_eq!(Readiness::clear().waits_for(), None);
}

#[test]
fn every_check_has_to_pass() {
    let with = |checks: &[State]| Readiness::clear().with_checks(checks).waits_for();
    assert_eq!(with(&[State::Success, State::Warning]), None);
    for state in [
        State::Pending,
        State::Running,
        State::Failure,
        State::Error,
        State::Cancelled,
    ] {
        assert_eq!(
            with(&[State::Success, state]),
            Some(Wait::Checks),
            "{state:?}"
        );
    }
}

#[test]
fn a_new_commit_waits_for_checks_like_the_last_one() {
    let due = Readiness::clear().with_checks_due(true);
    assert_eq!(due.waits_for(), Some(Wait::Checks));
    assert_eq!(due.with_checks(&[State::Success]).waits_for(), None);
}

#[test]
fn a_draft_a_conflict_and_a_reviewer_hold_it_back() {
    let clear = Readiness::clear();
    assert_eq!(
        clear.with_stage(Stage::Draft).waits_for(),
        Some(Wait::Draft)
    );
    assert_eq!(
        clear.with_fit(Fit::Conflicts).waits_for(),
        Some(Wait::Conflict)
    );
    assert_eq!(
        clear.with_changes_wanted(true).waits_for(),
        Some(Wait::Changes)
    );
}

#[test]
fn a_fast_forward_waits_until_the_head_contains_the_base() {
    let forward = Readiness::clear().with_style(MergeStyle::FastForward);
    assert_eq!(forward.waits_for(), Some(Wait::Behind));
    assert_eq!(forward.with_fit(Fit::FastForwards).waits_for(), None);
}
