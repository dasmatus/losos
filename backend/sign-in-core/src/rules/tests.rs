use super::{AppPath, Decision, Level};
use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;

fn groups(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn app_paths_match_like_the_old_rule() {
    for path in ["/cloud", "/cloud/", "/git?x"] {
        assert!(AppPath::holds(path), "{path}");
    }
    for path in ["/repos/api/v1/user", "/wiki/eva/notes/", "/kb/api/x"] {
        assert!(AppPath::holds(path), "{path}");
    }
    for path in ["/", "/cloudy", "/api/cloud", "cloud", "/settings"] {
        assert!(!AppPath::holds(path), "{path}");
    }
}

#[test]
fn a_path_nginx_normalises_is_held_too() {
    for path in [
        "//cloud/api/",
        "//repos/api/v1/user",
        "/./repos/",
        "/settings/../cloud/",
        "/%63loud/api/",
        "/%72epos/api/v1/user",
    ] {
        assert!(AppPath::holds(path), "{path}");
    }
}

#[test]
fn a_locked_person_keeps_the_admin_pages_only() {
    let locked = groups(&["losos-locked"]);
    assert_eq!(
        Decision::of(&locked, Level::OneFactor, "/settings/account"),
        Decision::Allow
    );
    assert_eq!(
        Decision::of(&locked, Level::OneFactor, "/cloud/"),
        Decision::Deny
    );
}

#[test]
fn a_second_factor_person_needs_a_second_step() {
    let two = groups(&["losos-two-factor"]);
    assert_eq!(Decision::of(&two, Level::OneFactor, "/"), Decision::SignIn);
    assert_eq!(Decision::of(&two, Level::TwoFactor, "/"), Decision::Allow);
    assert_eq!(
        Decision::of(&groups(&[]), Level::OneFactor, "/cloud/"),
        Decision::Allow
    );
}

#[test]
fn levels_round_trip_through_their_numbers() {
    for level in [Level::OneFactor, Level::TwoFactor] {
        assert_eq!(Level::from_number(i64::from(level.number())), Some(level));
    }
    assert_eq!(Level::from_number(0), None);
}
