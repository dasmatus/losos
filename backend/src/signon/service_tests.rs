//! Signing in against a real people file, the throttle and the rules.

use super::rules::Decision;
use super::service::{Refusal, Service};
use super::store::Store;
use super::token::Token;
use crate::people::People;
use crate::setup::Secret;

/// A password made fresh on every run, so none is written in the source.
fn password() -> String {
    Token::fresh().expect("random").expose().to_owned()
}

fn service(dir: &tempfile::TempDir, groups: &[&str], password: &str) -> Service {
    let people = People::new(dir.path().join("users.yml"), None);
    people
        .add(
            "eva",
            "Eva Nová",
            "eva@example.org",
            &Secret::new(password),
            groups,
        )
        .expect("add");
    Service::new(people, Store::memory().expect("store"))
}

#[test]
fn the_right_password_begins_a_session_that_opens_requests() {
    let dir = tempfile::tempdir().expect("dir");
    let right = password();
    let s = service(&dir, &["losos-admins"], &right);
    let token = s
        .sign_in("eva", &right, "192.0.2.1", false, 10)
        .expect("signed in");
    let verdict = s.check(Some(&token), "/cloud/", 11);
    assert_eq!(verdict.decision, Decision::Allow);
    assert_eq!(
        verdict.person.map(|p| p.display_name),
        Some("Eva Nová".to_owned())
    );
    assert_eq!(verdict.email, "eva@example.org");
    s.sign_out(&token, "192.0.2.1", 12);
    assert_eq!(s.check(Some(&token), "/", 13).decision, Decision::SignIn);
}

#[test]
fn wrong_and_unknown_are_one_answer_and_three_tries_ban() {
    let dir = tempfile::tempdir().expect("dir");
    let right = password();
    let wrong = password();
    let s = service(&dir, &[], &right);
    assert_eq!(
        s.sign_in("eva", &wrong, "192.0.2.2", false, 0),
        Err(Refusal::Wrong)
    );
    assert_eq!(
        s.sign_in("nobody", &wrong, "192.0.2.3", false, 0),
        Err(Refusal::Wrong)
    );
    assert_eq!(
        s.sign_in("eva", &wrong, "192.0.2.4", false, 1),
        Err(Refusal::Wrong)
    );
    assert_eq!(
        s.sign_in("eva", &wrong, "192.0.2.5", false, 2),
        Err(Refusal::Wrong)
    );
    assert_eq!(
        s.sign_in("eva", &right, "192.0.2.6", false, 3),
        Err(Refusal::Banned)
    );
    assert!(s.sign_in("eva", &right, "192.0.2.6", false, 303).is_ok());
}

#[test]
fn a_second_factor_person_with_a_password_session_must_go_on() {
    let dir = tempfile::tempdir().expect("dir");
    let right = password();
    let s = service(&dir, &["losos-two-factor"], &right);
    let token = s
        .sign_in("eva", &right, "192.0.2.1", false, 0)
        .expect("signed in");
    let verdict = s.check(Some(&token), "/", 1);
    assert_eq!(verdict.decision, Decision::SignIn);
    assert!(verdict.person.is_some(), "the page still learns who it is");
}

#[test]
fn a_removed_person_loses_every_session() {
    let dir = tempfile::tempdir().expect("dir");
    let right = password();
    let s = service(&dir, &[], &right);
    let token = s
        .sign_in("eva", &right, "192.0.2.1", false, 0)
        .expect("signed in");
    let people = People::new(dir.path().join("users.yml"), None);
    people
        .add(
            "oma",
            "Oma",
            "",
            &Secret::new(&password()),
            &["losos-admins"],
        )
        .expect("an administrator stays");
    people.set_disabled("eva", true, None).expect("disable");
    assert_eq!(s.check(Some(&token), "/", 1).decision, Decision::SignIn);
    people.set_disabled("eva", false, None).expect("enable");
    assert_eq!(
        s.check(Some(&token), "/", 2).decision,
        Decision::SignIn,
        "ended, not paused"
    );
}
