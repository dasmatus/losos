use crate::pulls::{CheckTally, PullOverview, ReviewStanding, StackPlace, TallyState, Verdicts};
use crate::records::{Review, ReviewState};
use alloc::string::{String, ToString};
use losos_states::State;
use serde_json::json;

/// Counts and verdicts in few words.
struct Few;

impl Few {
    fn tally(states: &[State]) -> CheckTally {
        let mut tally = CheckTally::default();
        for state in states {
            tally.add(*state, 1);
        }
        tally
    }

    fn standing(said: &[(&str, ReviewState)], requested: &[&str]) -> Option<ReviewStanding> {
        let reviews: alloc::vec::Vec<Review> = said
            .iter()
            .map(|(login, state)| {
                Review::build()
                    .id(1)
                    .issue_id(1)
                    .reviewer((*login).to_string())
                    .state(*state)
                    .body(String::new())
                    .commit_id("aa".to_string())
                    .created(String::new())
                    .done()
            })
            .collect();
        let requested: alloc::vec::Vec<String> =
            requested.iter().map(|login| (*login).to_string()).collect();
        Verdicts::latest(&reviews).standing(&requested)
    }
}

#[test]
fn a_cancelled_check_is_no_failure() {
    let state = |states: &[State]| Few::tally(states).state();
    assert_eq!(state(&[]), None);
    assert_eq!(
        state(&[State::Success, State::Cancelled]),
        Some(TallyState::Cancelled)
    );
    assert_eq!(
        state(&[State::Cancelled, State::Running]),
        Some(TallyState::Pending)
    );
    assert_eq!(
        state(&[State::Pending, State::Error]),
        Some(TallyState::Failure)
    );
    assert_eq!(
        state(&[State::Skipped, State::Warning]),
        Some(TallyState::Success)
    );
    assert_eq!(state(&[State::Skipped]), Some(TallyState::Skipped));
}

#[test]
fn an_overview_counts_each_kind_and_leaves_unknown_null() {
    let tally = Few::tally(&[
        State::Success,
        State::Warning,
        State::Failure,
        State::Error,
        State::Pending,
        State::Queued,
        State::Cancelled,
        State::Skipped,
    ]);
    let full = PullOverview::build()
        .checks(Some(tally))
        .comments(3)
        .review(Some(ReviewStanding::ChangesRequested))
        .linked_issues(None)
        .stack(Some(StackPlace::new(2, 5)))
        .done();
    assert_eq!(
        full.json(),
        json!({
            "checks": {
                "state": "failure", "total": 8, "success": 2, "failure": 2,
                "pending": 2, "cancelled": 1, "skipped": 1,
            },
            "comments": 3,
            "review": "changes_requested",
            "linked_issues": null,
            "stack": { "place": 2, "size": 5 },
        })
    );
}

#[test]
fn the_verdict_over_all_reviewers() {
    let (yes, no) = (ReviewState::Approved, ReviewState::ChangesRequested);
    assert_eq!(Few::standing(&[], &[]), None);
    assert_eq!(Few::standing(&[("eva", ReviewState::Commented)], &[]), None);
    assert_eq!(
        Few::standing(&[("eva", yes), ("bob", no)], &[]),
        Some(ReviewStanding::ChangesRequested)
    );
    assert_eq!(
        Few::standing(&[("bob", no), ("bob", yes)], &["jana"]),
        Some(ReviewStanding::Approved)
    );
    assert_eq!(
        Few::standing(&[("bob", no)], &["bob"]),
        Some(ReviewStanding::Requested),
        "asked again"
    );
}
