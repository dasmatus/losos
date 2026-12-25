use super::*;
use crate::accounts::sample::Sample;
use alloc::string::String;
use losos_states::State;

#[test]
fn a_check_needs_push_access_then_a_commit_then_a_status() {
    let mut status = NewStatus::build()
        .state(State::Success)
        .context(String::new())
        .description(String::new())
        .target_url("javascript:x".into())
        .done();
    let sha = "a".repeat(40);
    let said = |permission, sha: &str, status: &NewStatus| {
        Checks::settable(permission, sha, status).unwrap_err()
    };
    assert_eq!(said(Permission::Read, "x", &status).status(), 403);
    assert_eq!(
        *said(Permission::Write, "x", &status).message(),
        "A commit is 40 hex characters."
    );
    assert!(said(Permission::Write, &sha, &status)
        .message()
        .starts_with("The target URL"));
    status.set_target_url("/ci/runs/1".into());
    assert!(Checks::settable(Permission::Write, &sha, &status).is_ok());
}

#[test]
fn checks_are_shown_with_their_sum_and_signed() {
    assert_eq!(Checks::json(&[])["state"], "none");
    assert_eq!(Checks::creator(&Caller::admin()), "admin");
    let eva = Caller::person(Sample::user(2, "eva"));
    assert_eq!(Checks::creator(&eva), "eva");
}
