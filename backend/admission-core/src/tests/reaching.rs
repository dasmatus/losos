//! What each caller reaches.

use super::stand_ins::Home;
use crate::plugin::{Caller, Header};
use crate::principal::Principal;
use crate::reach::{Asked, House, Refused};
use crate::turned::Turned;

fn refused(who: &Principal, method: &str, path: &str) -> Option<Refused> {
    let home = Home::new();
    let asked = Asked::build()
        .method(method)
        .path(path)
        .pattern(path)
        .section(home.sections().section(method, path))
        .confirm(None)
        .done();
    Refused::of(who, &asked, &home)
}

fn person(groups: &[&str]) -> Principal {
    Principal::Person(Home::someone("eva", groups))
}

#[test]
fn the_spare_key_and_an_administrator_reach_everything() {
    for who in [Principal::Spare, person(&["losos-admins"])] {
        assert!(refused(&who, "POST", "/api/apply").is_none());
    }
}

#[test]
fn a_person_outside_a_section_is_told_which() {
    let refusal = refused(&person(&[]), "POST", "/api/apply").unwrap();
    assert_eq!(
        (refusal.outcome(), refusal.name().as_str()),
        ("forbidden", "eva")
    );
    let answer = refusal.into_answer();
    assert_eq!(answer.status(), 403);
    assert_eq!(answer.body()["section"], "admin");
}

#[test]
fn a_locked_person_reaches_only_their_own_account() {
    let locked = person(&["losos-locked", "losos-admins"]);
    let refusal = refused(&locked, "POST", "/api/apply").unwrap();
    assert_eq!(refusal.outcome(), "locked");
    assert_eq!(refusal.answer().body()["locked"], true);
    assert!(refused(&person(&["losos-locked"]), "GET", "/api/me").is_none());
}

#[test]
fn a_muted_person_reads_but_does_not_speak() {
    let speech = (("POST", "/api/account/profile"), ("GET", "/api/me"));
    let refusal = refused(&person(&["losos-account"]), speech.0 .0, speech.0 .1).unwrap();
    assert_eq!(refusal.outcome(), "muted");
    assert_eq!(refusal.answer().body()["muted"]["by"], "anna");
    assert!(refused(&person(&["losos-account"]), speech.1 .0, speech.1 .1).is_none());
}

#[test]
fn a_program_reaches_its_few_routes() {
    let someone = || Home::someone("anna", &["losos-admins"]);
    let backups = Principal::Backups(someone());
    assert!(refused(&backups, "POST", "/api/devices/backups").is_none());
    assert!(refused(&backups, "GET", "/api/state").is_some());
    let companion = Principal::Companion(someone());
    let refusal = refused(&companion, "POST", "/api/apply").unwrap();
    assert_eq!(refusal.answer().body()["agents"], true);
    let edge = refused(&Principal::Edge, "POST", "/api/apply").unwrap();
    assert_eq!(edge.name(), "edge");
}

#[test]
fn a_joined_box_leaves_its_people_to_the_gateway() {
    let refused = |who: &Principal, home: &Home, method: &str, pattern: &str| {
        let asked = Asked::build()
            .method(method)
            .path(pattern)
            .pattern(pattern)
            .section(home.sections().section(method, pattern))
            .confirm(None)
            .done();
        Refused::of(who, &asked, home)
    };
    let anna = Principal::Person(Home::someone("anna", &["losos-admins"]));
    for who in [&anna, &Principal::Spare] {
        let refusal = refused(who, &Home::joined(), "POST", "/api/people/remove").unwrap();
        assert_eq!(refusal.answer().body()["managedByEdge"], true);
        assert!(refused(who, &Home::new(), "POST", "/api/people/remove").is_none());
        assert!(refused(who, &Home::joined(), "GET", "/api/people").is_none());
    }
    let managed = "/api/people/managed";
    assert!(refused(&Principal::Edge, &Home::joined(), "POST", managed).is_none());
    assert!(refused(&anna, &Home::joined(), "GET", managed).is_some());
}

#[test]
fn a_plugins_own_call_is_held_to_the_same_sections() {
    let home = Home::new();
    let check = |caller: &Caller| caller.check(home.sections(), "POST", "/api/apply");
    assert_eq!(check(&Caller::Box), Ok(()));
    assert_eq!(check(&Caller::Anonymous).unwrap_err(), "unauthorized");
    assert!(check(&Caller::Edge).is_err());
    assert!(check(&Caller::Person(Home::someone("eva", &[]))).is_err());
    let admin = Home::someone("anna", &["losos-admins"]);
    assert_eq!(check(&Caller::Person(admin)), Ok(()));
}

#[test]
fn a_plugin_sees_no_credentials() {
    for name in ["authorization", "cookie", "x-losos-edge"] {
        assert!(!Header::reaches_plugin(name));
    }
    assert!(Header::reaches_plugin("accept-language"));
    assert!(!Header::leaves_plugin("transfer-encoding"));
    assert!(Header::leaves_plugin("etag"));
}

#[test]
fn a_market_read_in_schizo_mode_is_an_answer_and_a_write_is_not() {
    let read = Turned::Schizo { reads: true }.answer();
    assert_eq!(
        (read.status(), &read.body()["available"]),
        (200, &false.into())
    );
    assert_eq!(Turned::Schizo { reads: false }.answer().status(), 403);
    let wait = Turned::Throttled(7).answer();
    assert_eq!((wait.status(), wait.retry_after()), (429, Some(7)));
    assert_eq!(Turned::Unknown.answer().status(), 401);
    assert_eq!(Turned::NoAccount.answer().body()["noAccount"], true);
}
