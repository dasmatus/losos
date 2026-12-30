//! Who a request is taken to come from.

use alloc::string::ToString;

use super::stand_ins::{Home, Request};
use crate::identity::Identity;
use crate::principal::Principal;
use crate::remote::Remote;
use crate::secret::Secret;

fn asked(loopback: bool, headers: &[(&str, &str)]) -> Option<alloc::string::String> {
    let who = Identity::of(&Request(loopback, headers), &Home::new())?;
    Some(who.audit_name().to_string())
}

#[test]
fn the_admin_token_is_the_spare_key_or_whom_it_names() {
    let token = ("authorization", "bearer spare");
    assert_eq!(asked(false, &[token]).as_deref(), Some("spare-key"));
    let eva = asked(false, &[token, ("x-losos-as", "eva")]);
    assert_eq!(eva.as_deref(), Some("eva"));
    assert_eq!(asked(false, &[token, ("x-losos-as", "nobody")]), None);
}

#[test]
fn nginx_names_a_person_only_from_the_box_itself() {
    let named = [("remote-user", "eva")];
    assert_eq!(asked(true, &named).as_deref(), Some("eva"));
    assert_eq!(asked(false, &named), None);
    assert_eq!(asked(true, &[("remote-user", "")]), None);
}

#[test]
fn a_request_through_the_tunnel_is_the_edge_or_nobody() {
    let via = ("x-losos-via-edge", "1");
    let edge = ("x-losos-edge", "edge");
    assert_eq!(asked(true, &[via, edge]).as_deref(), Some("edge"));
    assert_eq!(asked(false, &[via, edge]), None);
    // Neither the spare key nor a person's name helps there.
    let more = [
        via,
        ("authorization", "Bearer spare"),
        ("remote-user", "eva"),
    ];
    assert_eq!(asked(true, &more), None);
}

#[test]
fn a_wrong_token_is_nobody_even_beside_a_name() {
    let wrong = [("authorization", "Bearer guess"), ("remote-user", "eva")];
    assert_eq!(asked(true, &wrong), None);
}

#[test]
fn a_login_token_acts_as_its_client_may() {
    let who = |kind: &str| {
        let bearer = alloc::format!("Bearer losos_at_x_{kind}");
        let headers = [("authorization", bearer.as_str()), ("host", "box.local")];
        Identity::of(&Request(true, &headers), &Home::new()).unwrap()
    };
    let companion = who("companion");
    assert!(matches!(companion, Principal::Companion(_)) && !companion.is_admin());
    let backups = who("backups");
    assert!(matches!(backups, Principal::Backups(_)) && !backups.is_admin());
    assert!(who("tui").is_admin());
}

#[test]
fn templates_land_in_the_owners_or_the_persons_own_cloud() {
    let person = |groups| Principal::Person(Home::someone("eva", groups));
    assert_eq!(person(&["losos-owner"]).cloud_user(), "notshared");
    assert_eq!(person(&[]).cloud_user(), "eva");
    assert_eq!(Principal::Spare.cloud_user(), "notshared");
}

#[test]
fn a_secret_is_compared_whole_and_never_empty() {
    assert!(Secret::is_kept("abc", "abc\n"));
    assert!(!Secret::is_kept("abd", "abc\n"));
    assert!(!Secret::is_kept("", "\n"));
    assert_eq!(Secret::bearer("Basic abc"), None);
}

#[test]
fn a_real_address_counts_only_from_nginx() {
    let (nginx, lan) = ("127.0.0.1".parse().ok(), "192.168.1.9".parse().ok());
    assert_eq!(Remote::of(nginx, Some(" 192.168.1.7 ")), "192.168.1.7");
    assert_eq!(Remote::of(nginx, Some("not an address")), "127.0.0.1");
    assert_eq!(Remote::of(lan, Some("192.168.1.7")), "192.168.1.9");
    assert_eq!(Remote::of(None, None), "unknown");
}
